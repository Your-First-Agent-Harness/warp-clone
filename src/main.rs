//! termblock 二进制入口(Day 1 骨架)。
//!
//! `--selftest`:无 TTY 自检,供 CI 使用;
//! `hello`(默认):打印一个文本版 hello Block,D6 起替换为 ratatui 渲染。

use termblock::block::{Block, BlockKind, BlockStatus};

fn main() {
    let arg = std::env::args().nth(1);
    match arg.as_deref() {
        Some("--selftest") => {
            let block = Block::new(0, BlockKind::Agent, "selftest").finish(BlockStatus::Success);
            assert_eq!(block.status, BlockStatus::Success);
            println!("termblock selftest OK");
        }
        _ => {
            let block = Block::new(1, BlockKind::Command, "echo hello");
            println!(
                "termblock v0.0.1 — clean-room block terminal (Day 1 skeleton)\n[Block #{} {:?}] {}",
                block.id,
                block.kind,
                block.text
            );
        }
    }
}
