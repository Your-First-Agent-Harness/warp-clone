//! Deterministic command/session boundary built on the Block model.

use crate::block::{Block, BlockKind, BlockStatus};
use crate::fault::{classify_command_output, classify_shell_error};
use crate::platform::{ShellEnvironment, TerminationPolicy};
use crate::render::BlockList;
use crate::search;
use crate::security::{invalid_command_error, redact_standard_secrets, validate_command};
use std::io::{self, Read};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutput {
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
    pub stdout_truncated: bool,
    pub stderr_truncated: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShellOptions {
    pub timeout: Duration,
    pub max_output_bytes: usize,
}

impl Default for ShellOptions {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(30),
            max_output_bytes: 64 * 1024,
        }
    }
}

pub trait CommandRunner {
    fn run(&mut self, command: &str) -> io::Result<CommandOutput>;

    fn run_with_options(
        &mut self,
        command: &str,
        _options: ShellOptions,
    ) -> io::Result<CommandOutput> {
        self.run(command)
    }
}

/// The real process runner. It deliberately uses a one-shot shell command rather than a PTY;
/// the session/block boundary is testable without terminal-specific behavior.
#[derive(Debug, Default)]
pub struct ProcessRunner;

impl CommandRunner for ProcessRunner {
    fn run(&mut self, command: &str) -> io::Result<CommandOutput> {
        self.run_with_options(command, ShellOptions::default())
    }

    fn run_with_options(
        &mut self,
        command: &str,
        options: ShellOptions,
    ) -> io::Result<CommandOutput> {
        let environment = ShellEnvironment::current();
        #[cfg(windows)]
        let mut child = Command::new(&environment.shell)
            .args(["/C", command])
            .env("PATH", &environment.path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        #[cfg(not(windows))]
        let mut child = Command::new(&environment.shell)
            .args(environment.command_args(command))
            .env("PATH", &environment.path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let stdout = child.stdout.take().expect("stdout was piped");
        let stderr = child.stderr.take().expect("stderr was piped");
        let max = options.max_output_bytes;
        let out_thread = thread::spawn(move || read_capped(stdout, max));
        let err_thread = thread::spawn(move || read_capped(stderr, max));
        let deadline = Instant::now() + options.timeout;
        let mut timed_out = false;
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break status.code().unwrap_or(1);
            }
            if Instant::now() >= deadline {
                timed_out = true;
                let _termination = TerminationPolicy::timeout();
                child.kill()?;
                break child.wait()?.code().unwrap_or(1);
            }
            thread::sleep(Duration::from_millis(5));
        };
        let (stdout, stdout_truncated) = out_thread
            .join()
            .map_err(|_| io::Error::other("stdout reader panicked"))?;
        let (stderr, stderr_truncated) = err_thread
            .join()
            .map_err(|_| io::Error::other("stderr reader panicked"))?;
        Ok(CommandOutput {
            status,
            stdout,
            stderr,
            timed_out,
            stdout_truncated,
            stderr_truncated,
        })
    }
}

fn read_capped<R: Read>(mut reader: R, max: usize) -> (String, bool) {
    let mut bytes = Vec::new();
    reader.read_to_end(&mut bytes).ok();
    let truncated = bytes.len() > max;
    bytes.truncate(max);
    (String::from_utf8_lossy(&bytes).into_owned(), truncated)
}

#[derive(Debug, Default)]
pub struct ShellSession {
    blocks: Vec<Block>,
    next_id: u64,
}

impl ShellSession {
    pub fn new() -> Self {
        Self {
            blocks: Vec::new(),
            next_id: 0,
        }
    }

    /// Rebuilds a session after a restart. IDs are continued from the highest
    /// persisted block, making subsequent writes deterministic.
    pub fn from_blocks(blocks: Vec<Block>) -> Self {
        let next_id = blocks
            .iter()
            .map(|block| block.id)
            .max()
            .and_then(|id| id.checked_add(1))
            .unwrap_or(0);
        Self { blocks, next_id }
    }

    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    pub fn next_block_id(&self) -> u64 {
        self.next_id
    }

    /// Finds matching blocks in stable session order using literal substring matching.
    pub fn search(&self, query: &str) -> Vec<&Block> {
        search::search_blocks(&self.blocks, query)
    }

    /// Finds matching command blocks in stable session order.
    pub fn search_command_history(&self, query: &str) -> Vec<&Block> {
        search::search_command_history(&self.blocks, query)
    }

    pub fn record_agent(&mut self, text: impl Into<String>, status: BlockStatus) {
        let id = self.next_id();
        self.blocks
            .push(Block::new(id, BlockKind::Agent, text).finish(status));
    }
    pub fn run(&mut self, command: &str) -> io::Result<()> {
        self.run_with_options(command, ShellOptions::default())
    }
    pub fn run_with<R: CommandRunner>(&mut self, runner: &mut R, command: &str) -> io::Result<()> {
        self.run_with_options_and_runner(runner, command, ShellOptions::default())
    }
    pub fn run_with_options(&mut self, command: &str, options: ShellOptions) -> io::Result<()> {
        let mut runner = ProcessRunner;
        self.run_with_options_and_runner(&mut runner, command, options)
    }
    pub fn run_with_options_and_runner<R: CommandRunner>(
        &mut self,
        runner: &mut R,
        command: &str,
        options: ShellOptions,
    ) -> io::Result<()> {
        validate_command(command).map_err(invalid_command_error)?;
        let command_id = self.next_id();
        match runner.run_with_options(command, options) {
            Ok(output) => {
                let status = if output.status == 0 && !output.timed_out {
                    BlockStatus::Success
                } else {
                    BlockStatus::Error
                };
                self.blocks
                    .push(Block::new(command_id, BlockKind::Command, command).finish(status));
                let output_id = self.next_id();
                self.blocks.push(
                    Block::new(
                        output_id,
                        BlockKind::Output,
                        redact_standard_secrets(&merge_output(&output)),
                    )
                    .finish(status),
                );
            }
            Err(error) => {
                self.blocks.push(
                    Block::new(command_id, BlockKind::Command, command).finish(BlockStatus::Error),
                );
                let output_id = self.next_id();
                self.blocks.push(
                    Block::new(
                        output_id,
                        BlockKind::Output,
                        classify_shell_error(&error).to_string(),
                    )
                    .finish(BlockStatus::Error),
                );
            }
        }
        Ok(())
    }
    pub fn render(&self, viewport_height: usize) -> Vec<String> {
        BlockList::from_slice(self.blocks.as_slice(), viewport_height).render()
    }
    fn next_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
}

fn merge_output(output: &CommandOutput) -> String {
    let mut text = match (output.stdout.is_empty(), output.stderr.is_empty()) {
        (true, true) => String::new(),
        (false, true) => output.stdout.clone(),
        (true, false) => output.stderr.clone(),
        (false, false) => format!(
            "{}\n{}",
            output.stdout.trim_end_matches('\n'),
            output.stderr
        ),
    };
    if let Some(fault) = classify_command_output(output) {
        text.push_str(&format!("\n[{fault}]"));
    }
    if output.stdout_truncated || output.stderr_truncated {
        text.push_str("\n[output truncated]");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fake(CommandOutput);
    impl CommandRunner for Fake {
        fn run(&mut self, _: &str) -> io::Result<CommandOutput> {
            Ok(self.0.clone())
        }
    }
    fn output(status: i32, stdout: &str, stderr: &str) -> CommandOutput {
        CommandOutput {
            status,
            stdout: stdout.into(),
            stderr: stderr.into(),
            timed_out: false,
            stdout_truncated: false,
            stderr_truncated: false,
        }
    }
    #[test]
    fn records_command_and_output_blocks_in_order() {
        let mut session = ShellSession::new();
        let mut runner = Fake(output(0, "hello\n", ""));
        session.run_with(&mut runner, "printf hello").unwrap();
        assert_eq!(session.blocks()[0].status, BlockStatus::Success);
        assert_eq!(session.blocks()[1].text, "hello\n");
    }
    #[test]
    fn timeout_and_truncation_are_visible_in_agent_block_stream() {
        let mut session = ShellSession::new();
        let mut runner = Fake(CommandOutput {
            status: 124,
            stdout: "out".into(),
            stderr: "err".into(),
            timed_out: true,
            stdout_truncated: true,
            stderr_truncated: false,
        });
        session
            .run_with_options_and_runner(
                &mut runner,
                "slow",
                ShellOptions {
                    timeout: Duration::from_millis(1),
                    max_output_bytes: 1,
                },
            )
            .unwrap();
        assert_eq!(session.blocks()[0].status, BlockStatus::Error);
        assert!(session.blocks()[1].text.contains("timed out"));
        assert!(session.blocks()[1].text.contains("truncated"));
    }
    #[test]
    fn fake_runner_is_deterministic() {
        let mut runner = Fake(output(7, "out", "err\n"));
        let mut session = ShellSession::new();
        session.run_with(&mut runner, "fail").unwrap();
        assert!(session.blocks()[1]
            .text
            .starts_with("out\nerr\n\n[nonzero exit (7): err\n]"));
    }

    #[cfg(unix)]
    #[test]
    fn real_runner_captures_stdout_and_exit_status() {
        let mut session = ShellSession::new();
        session
            .run_with_options(
                "printf real",
                ShellOptions {
                    timeout: Duration::from_secs(1),
                    max_output_bytes: 32,
                },
            )
            .unwrap();
        assert_eq!(session.blocks()[0].status, BlockStatus::Success);
        assert_eq!(session.blocks()[1].text, "real");
    }
}
