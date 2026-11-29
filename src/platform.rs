//! Platform boundaries for shell startup and process termination.
//!
//! The policy is intentionally platform-neutral: macOS can use the same deterministic
//! contract as other Unix hosts, while a future PTY backend can provide native signals.

use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellEnvironment {
    pub shell: PathBuf,
    pub path: String,
}

impl ShellEnvironment {
    /// Builds the shell environment from explicit variables, making startup behavior testable.
    pub fn from_pairs<I, K, V>(variables: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let mut shell = None;
        let mut path = None;
        for (key, value) in variables {
            match key.as_ref() {
                "SHELL" if !value.as_ref().is_empty() => shell = Some(value.as_ref().into()),
                "PATH" => path = Some(value.as_ref().to_owned()),
                _ => {}
            }
        }
        Self {
            shell: shell.unwrap_or_else(default_shell),
            path: normalize_path(path.as_deref().unwrap_or(default_path())),
        }
    }

    pub fn current() -> Self {
        Self::from_pairs(std::env::vars())
    }

    /// Login shells receive `-l` so macOS launch environments load the user's shell setup.
    pub fn command_args<'a>(&self, command: &'a str) -> [&'a str; 3] {
        ["-l", "-c", command]
    }
}

fn default_shell() -> PathBuf {
    #[cfg(windows)]
    {
        PathBuf::from("cmd")
    }
    #[cfg(not(windows))]
    {
        PathBuf::from("/bin/sh")
    }
}

fn default_path() -> &'static str {
    #[cfg(windows)]
    {
        ""
    }
    #[cfg(not(windows))]
    {
        "/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin"
    }
}

/// Removes empty components, normalizes separators, and keeps the first occurrence.
/// Empty PATH entries imply the current directory and are deliberately not retained.
pub fn normalize_path(path: &str) -> String {
    let mut seen = HashSet::new();
    path.split(':')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .filter(|part| seen.insert(*part))
        .collect::<Vec<_>>()
        .join(":")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminationSignal {
    Interrupt,
    Terminate,
    Kill,
}

/// Portable termination policy. Native PTY implementations may translate these events to
/// platform signals; the fallback records the same deterministic escalation decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminationPolicy {
    pub signal: TerminationSignal,
    pub forced: bool,
}

impl TerminationPolicy {
    pub fn timeout() -> Self {
        Self {
            signal: TerminationSignal::Kill,
            forced: true,
        }
    }

    pub fn interrupted() -> Self {
        Self {
            signal: TerminationSignal::Interrupt,
            forced: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_path_deterministically_and_drops_current_directory() {
        assert_eq!(
            normalize_path(":/bin:/usr/bin:/bin: /opt/bin:"),
            "/bin:/usr/bin:/opt/bin"
        );
    }

    #[test]
    fn login_shell_and_path_are_taken_from_explicit_environment() {
        let env = ShellEnvironment::from_pairs([
            ("SHELL", "/bin/zsh"),
            ("PATH", "/custom::/bin:/custom"),
        ]);
        assert_eq!(env.shell, PathBuf::from("/bin/zsh"));
        assert_eq!(env.path, "/custom:/bin");
        assert_eq!(env.command_args("echo ok"), ["-l", "-c", "echo ok"]);
    }

    #[test]
    fn portable_timeout_is_forced_kill() {
        assert_eq!(TerminationPolicy::timeout().signal, TerminationSignal::Kill);
        assert!(TerminationPolicy::timeout().forced);
        assert_eq!(
            TerminationPolicy::interrupted().signal,
            TerminationSignal::Interrupt
        );
    }
}
