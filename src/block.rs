//! Durable Block model for command, output, and agent records.

use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlockKind {
    Command,
    Output,
    Agent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlockStatus {
    Running,
    Success,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Block {
    pub id: u64,
    pub kind: BlockKind,
    pub timestamp_ms: u128,
    pub text: String,
    pub status: BlockStatus,
}

impl Block {
    pub fn new(id: u64, kind: BlockKind, text: impl Into<String>) -> Self {
        Self {
            id,
            kind,
            timestamp_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system clock before UNIX epoch")
                .as_millis(),
            text: text.into(),
            status: BlockStatus::Running,
        }
    }

    pub fn finish(mut self, status: BlockStatus) -> Self {
        self.status = status;
        self
    }

    pub fn is_terminal(&self) -> bool {
        matches!(self.status, BlockStatus::Success | BlockStatus::Error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_lifecycle() {
        let block = Block::new(1, BlockKind::Command, "echo hello");
        assert_eq!(block.status, BlockStatus::Running);
        let done = block.finish(BlockStatus::Success);
        assert!(done.is_terminal());
        assert_eq!(done.kind, BlockKind::Command);
        assert!(done.timestamp_ms > 0);
    }

    #[test]
    fn block_kinds_are_distinct() {
        assert_ne!(BlockKind::Command, BlockKind::Output);
        assert_ne!(BlockKind::Output, BlockKind::Agent);
    }
}
