//! Security boundaries for command execution, filesystem access, and evidence text.

use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecurityError {
    ShellSyntax(String),
    PathOutsideRoot { path: PathBuf, root: PathBuf },
}

impl std::fmt::Display for SecurityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ShellSyntax(reason) => write!(f, "command rejected: {reason}"),
            Self::PathOutsideRoot { path, root } => {
                write!(f, "path {} is outside {}", path.display(), root.display())
            }
        }
    }
}

impl std::error::Error for SecurityError {}

/// Reject shell control syntax at the command boundary. Commands remain compatible with
/// ordinary quoted arguments, while chaining, substitution, redirects, and newlines must be
/// explicitly handled by a future structured-command API.
pub fn validate_command(command: &str) -> Result<(), SecurityError> {
    if command.trim().is_empty() {
        return Err(SecurityError::ShellSyntax("empty command".into()));
    }
    let dangerous = [";", "&&", "||", "|", ">", "<", "`", "$(", "\n", "\r"];
    if let Some(token) = dangerous.iter().find(|token| command.contains(**token)) {
        return Err(SecurityError::ShellSyntax(format!(
            "shell operator {token:?}"
        )));
    }
    Ok(())
}

/// Resolve a path and ensure it stays below `root`, including symlink escapes.
pub fn confined_path(
    root: impl AsRef<Path>,
    path: impl AsRef<Path>,
) -> Result<PathBuf, SecurityError> {
    let root = root
        .as_ref()
        .canonicalize()
        .map_err(|_| SecurityError::PathOutsideRoot {
            path: path.as_ref().to_path_buf(),
            root: root.as_ref().to_path_buf(),
        })?;
    let candidate = if path.as_ref().exists() {
        path.as_ref().canonicalize()
    } else {
        let parent = path.as_ref().parent().unwrap_or_else(|| Path::new("."));
        parent
            .canonicalize()
            .map(|parent| parent.join(path.as_ref().file_name().unwrap_or_default()))
    };
    let candidate = candidate.map_err(|_| SecurityError::PathOutsideRoot {
        path: path.as_ref().to_path_buf(),
        root: root.clone(),
    })?;
    if candidate == root || candidate.starts_with(&root) {
        Ok(candidate)
    } else {
        Err(SecurityError::PathOutsideRoot {
            path: candidate,
            root,
        })
    }
}

/// Redact known secret values before text is persisted, rendered, or put in evidence.
pub fn redact_secrets(text: &str, secrets: impl IntoIterator<Item = impl AsRef<str>>) -> String {
    let mut result = text.to_owned();
    for secret in secrets {
        let secret = secret.as_ref();
        if !secret.is_empty() {
            result = result.replace(secret, "[REDACTED]");
        }
    }
    result
}

/// Redact common inline credential forms without requiring callers to know the value first.
pub fn redact_standard_secrets(text: &str) -> String {
    let mut result = text.to_owned();
    for key in ["API_KEY", "TOKEN", "PASSWORD", "SECRET"] {
        result = redact_assignment(&result, key);
    }
    result
}

fn redact_assignment(text: &str, key: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(key) {
        let end_key = start + key.len();
        result.push_str(&rest[..end_key]);
        let suffix = &rest[end_key..];
        if let Some(value_start) = suffix.find(['=', ':']) {
            result.push_str(&suffix[..=value_start]);
            let value = &suffix[value_start + 1..];
            let tail_start = value.find(char::is_whitespace).unwrap_or(value.len());
            result.push_str("[REDACTED]");
            rest = &value[tail_start..];
        } else {
            rest = suffix;
        }
    }
    result.push_str(rest);
    result
}

pub fn invalid_command_error(error: SecurityError) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn rejects_injection_operators() {
        for command in [
            "echo ok; touch pwned",
            "echo $(id)",
            "cat x | sh",
            "echo ok\nwhoami",
        ] {
            assert!(validate_command(command).is_err());
        }
        assert!(validate_command("printf 'hello world'").is_ok());
    }

    #[test]
    fn confines_traversal_and_allows_child() {
        let root = std::env::temp_dir().join(format!("termblock-security-{}", std::process::id()));
        fs::create_dir_all(root.join("child")).unwrap();
        assert!(confined_path(&root, root.join("child/file")).is_ok());
        assert!(confined_path(&root, root.join("../escape")).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn redacts_values_and_common_assignments() {
        assert_eq!(redact_secrets("key=abc", ["abc"]), "key=[REDACTED]");
        assert_eq!(
            redact_standard_secrets("API_KEY=abc TOKEN: xyz"),
            "API_KEY=[REDACTED] TOKEN:[REDACTED] xyz"
        );
    }
}
