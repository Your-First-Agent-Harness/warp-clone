//! Day 1 集成测试:验证 lib 目标可被外部测试箱访问(为后续 PTY/持久化测试铺路)。

use termblock::block::{Block, BlockKind, BlockStatus};

#[test]
fn smoke_block_from_integration_crate() {
    let block = Block::new(42, BlockKind::Output, "pong").finish(BlockStatus::Success);
    assert_eq!(block.id, 42);
    assert_eq!(block.kind, BlockKind::Output);
    assert_eq!(block.status, BlockStatus::Success);
    assert_eq!(block.text, "pong");
}
