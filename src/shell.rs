//! Deterministic command/session boundary built on the Block model.

use crate::block::{Block, BlockKind, BlockStatus};
use crate::render::BlockList;
use std::io;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutput {
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
}

pub trait CommandRunner {
    fn run(&mut self, command: &str) -> io::Result<CommandOutput>;
}

/// The real process runner. It deliberately uses a one-shot shell command rather than a PTY;
/// the session/block boundary is testable without terminal-specific behavior.
#[derive(Debug, Default)]
pub struct ProcessRunner;

impl CommandRunner for ProcessRunner {
    fn run(&mut self, command: &str) -> io::Result<CommandOutput> {
        #[cfg(windows)]
        let output = Command::new("cmd").args(["/C", command]).output()?;
        #[cfg(not(windows))]
        let output = Command::new("sh").args(["-c", command]).output()?;
        Ok(CommandOutput {
            status: output.status.code().unwrap_or(1),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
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

    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// Records an agent round in the same durable block stream as shell output.
    pub fn record_agent(&mut self, text: impl Into<String>, status: BlockStatus) {
        let id = self.next_id();
        self.blocks
            .push(Block::new(id, BlockKind::Agent, text).finish(status));
    }

    pub fn run(&mut self, command: &str) -> io::Result<()> {
        let mut runner = ProcessRunner;
        self.run_with(&mut runner, command)
    }

    pub fn run_with<R: CommandRunner>(&mut self, runner: &mut R, command: &str) -> io::Result<()> {
        let command_id = self.next_id();
        let result = runner.run(command);
        match result {
            Ok(output) => {
                let status = if output.status == 0 {
                    BlockStatus::Success
                } else {
                    BlockStatus::Error
                };
                self.blocks
                    .push(Block::new(command_id, BlockKind::Command, command).finish(status));
                let output_id = self.next_id();
                self.blocks.push(
                    Block::new(output_id, BlockKind::Output, merge_output(&output)).finish(status),
                );
            }
            Err(error) => {
                self.blocks.push(
                    Block::new(command_id, BlockKind::Command, command).finish(BlockStatus::Error),
                );
                let output_id = self.next_id();
                self.blocks.push(
                    Block::new(output_id, BlockKind::Output, error.to_string())
                        .finish(BlockStatus::Error),
                );
            }
        }
        Ok(())
    }

    pub fn render(&self, viewport_height: usize) -> Vec<String> {
        BlockList::new(self.blocks.clone(), viewport_height).render()
    }

    fn next_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
}

fn merge_output(output: &CommandOutput) -> String {
    match (output.stdout.is_empty(), output.stderr.is_empty()) {
        (true, true) => String::new(),
        (false, true) => output.stdout.clone(),
        (true, false) => output.stderr.clone(),
        (false, false) => format!(
            "{}\n{}",
            output.stdout.trim_end_matches('\n'),
            output.stderr
        ),
    }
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

    #[test]
    fn records_command_and_output_blocks_in_order() {
        let mut session = ShellSession::new();
        let mut runner = Fake(CommandOutput {
            status: 0,
            stdout: "hello\n".into(),
            stderr: String::new(),
        });
        session.run_with(&mut runner, "printf hello").unwrap();
        assert_eq!(session.blocks().len(), 2);
        assert_eq!(session.blocks()[0].kind, BlockKind::Command);
        assert_eq!(session.blocks()[0].status, BlockStatus::Success);
        assert_eq!(session.blocks()[1].text, "hello\n");
        assert_eq!(
            session.render(2),
            vec![
                "> #0 command [success] printf hello",
                "  #1 output [success] hello\\n"
            ]
        );
    }

    #[test]
    fn nonzero_status_is_error_and_stderr_is_retained() {
        let mut session = ShellSession::new();
        let mut runner = Fake(CommandOutput {
            status: 7,
            stdout: "out".into(),
            stderr: "err\n".into(),
        });
        session.run_with(&mut runner, "fail").unwrap();
        assert_eq!(session.blocks()[0].status, BlockStatus::Error);
        assert_eq!(session.blocks()[1].text, "out\nerr\n");
    }
}
