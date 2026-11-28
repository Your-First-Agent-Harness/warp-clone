//! Block 数据模型(Day 1 最小版)。
//!
//! 上游的核心范式:一条命令及其输出构成一个 UI 单元(Block),携带类型、时间戳与状态。
//! 这里先落地枚举与结构体,D3 起补充 agent 类 Block 与状态机。

use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    /// 用户键入并执行的命令
    Command,
    /// 命令的输出
    Output,
    /// agent 产生的内容(问答、审批、diff)
    Agent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockStatus {
    Running,
    Success,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_lifecycle() {
        let block = Block::new(1, BlockKind::Command, "echo hello");
        assert_eq!(block.status, BlockStatus::Running);
        let done = block.finish(BlockStatus::Success);
        assert_eq!(done.status, BlockStatus::Success);
        assert_eq!(done.kind, BlockKind::Command);
        assert!(done.timestamp_ms > 0);
    }

    #[test]
    fn block_kinds_are_distinct() {
        assert_ne!(BlockKind::Command, BlockKind::Output);
        assert_ne!(BlockKind::Output, BlockKind::Agent);
    }
}
