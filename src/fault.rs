//! Typed fault classification and deterministic retry policy for external boundaries.

use crate::llm::LlmError;
use crate::shell::CommandOutput;
use std::fmt;
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultKind {
    ApiFailure,
    ShellPtyDeath,
    NonZeroExit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    ApiFailure(String),
    ShellPtyDeath(String),
    NonZeroExit { status: i32, stderr: String },
}

impl Fault {
    pub fn kind(&self) -> FaultKind {
        match self {
            Self::ApiFailure(_) => FaultKind::ApiFailure,
            Self::ShellPtyDeath(_) => FaultKind::ShellPtyDeath,
            Self::NonZeroExit { .. } => FaultKind::NonZeroExit,
        }
    }

    pub fn retryable(&self) -> bool {
        !matches!(self, Self::NonZeroExit { .. })
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ApiFailure(message) => write!(f, "api failure: {message}"),
            Self::ShellPtyDeath(message) => write!(f, "shell/pty death: {message}"),
            Self::NonZeroExit { status, stderr } => {
                write!(
                    f,
                    "nonzero exit ({status}){}",
                    if stderr.is_empty() {
                        "".into()
                    } else {
                        format!(": {stderr}")
                    }
                )
            }
        }
    }
}

impl std::error::Error for Fault {}

pub fn classify_api_error(error: &LlmError) -> Fault {
    Fault::ApiFailure(error.to_string())
}

pub fn classify_shell_error(error: &io::Error) -> Fault {
    Fault::ShellPtyDeath(error.to_string())
}

pub fn classify_command_output(output: &CommandOutput) -> Option<Fault> {
    if output.status == 0 && !output.timed_out {
        None
    } else if output.timed_out {
        Some(Fault::ShellPtyDeath("command timed out".into()))
    } else {
        Some(Fault::NonZeroExit {
            status: output.status,
            stderr: output.stderr.clone(),
        })
    }
}

/// Runs an operation a bounded number of times. API and shell/PTY faults are
/// retried; deterministic command failures are returned immediately.
pub fn retry<T, F>(max_attempts: usize, mut operation: F) -> Result<T, Fault>
where
    F: FnMut() -> Result<T, Fault>,
{
    let attempts = max_attempts.max(1);
    let mut last = None;
    for _ in 0..attempts {
        match operation() {
            Ok(value) => return Ok(value),
            Err(error) if error.retryable() => last = Some(error),
            Err(error) => return Err(error),
        }
    }
    Err(last.expect("retry loop always records a failure"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_faults_are_distinct_and_only_transient_faults_retry() {
        assert_eq!(Fault::ApiFailure("x".into()).kind(), FaultKind::ApiFailure);
        assert!(Fault::ShellPtyDeath("dead".into()).retryable());
        assert!(!Fault::NonZeroExit {
            status: 7,
            stderr: "no".into()
        }
        .retryable());
    }

    #[test]
    fn retry_injection_succeeds_after_one_transient_failure() {
        let mut calls = 0;
        let result = retry(2, || {
            calls += 1;
            if calls == 1 {
                Err(Fault::ApiFailure("injected".into()))
            } else {
                Ok("ok")
            }
        });
        assert_eq!(result, Ok("ok"));
        assert_eq!(calls, 2);
    }

    #[test]
    fn nonzero_injection_is_not_retried() {
        let mut calls = 0;
        let result: Result<(), _> = retry(3, || {
            calls += 1;
            Err(Fault::NonZeroExit {
                status: 9,
                stderr: "boom".into(),
            })
        });
        assert!(matches!(result, Err(Fault::NonZeroExit { status: 9, .. })));
        assert_eq!(calls, 1);
    }
}
