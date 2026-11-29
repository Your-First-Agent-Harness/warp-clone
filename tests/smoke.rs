//! Day 1 集成测试:验证 lib 目标可被外部测试箱访问(为后续 PTY/持久化测试铺路)。

use termblock::block::{Block, BlockKind, BlockStatus};
use termblock::llm::{
    parse_command_response, CommandPrompt, MockStreamingTransport, StreamingClient,
};
use termblock::render::BlockList;
use termblock::shell_integration::{Osc133Parser, ShellEvent};

#[test]
fn smoke_osc133_fixture() {
    let fixture = include_str!("fixtures/osc133-basic.txt")
        .replace("\\x1b", "\x1b")
        .replace("\\x07", "\x07");
    let mut parser = Osc133Parser::new();
    let events = parser.feed(&fixture);
    assert_eq!(events[0], ShellEvent::Output("output before\n".into()));
    assert!(events.contains(&ShellEvent::PromptStart));
    assert!(events.contains(&ShellEvent::CommandEnd { status: Some(0) }));
    assert!(events.contains(&ShellEvent::CommandFinished {
        duration_ms: Some(4)
    }));
}

#[test]
fn smoke_block_from_integration_crate() {
    let block = Block::new(42, BlockKind::Output, "pong").finish(BlockStatus::Success);
    assert_eq!(block.id, 42);
    assert_eq!(block.kind, BlockKind::Output);
    assert_eq!(block.status, BlockStatus::Success);
    assert_eq!(block.text, "pong");
}

#[test]
fn smoke_offline_nl_command_stream() {
    let transport = MockStreamingTransport::new([r#"{"command":"ls -la"}"#]);
    let mut client = StreamingClient::new("mock", transport);
    let prompt = CommandPrompt::build("list files");
    let response = client.complete(&prompt, |_| {}).unwrap();
    assert_eq!(parse_command_response(&response).unwrap().command, "ls -la");
}

#[test]
fn smoke_render_selection_and_scroll() {
    let blocks = (1..=3)
        .map(|id| Block {
            id,
            kind: BlockKind::Output,
            timestamp_ms: 1_700_000_000_000 + id as u128,
            text: format!("line-{id}"),
            status: BlockStatus::Success,
        })
        .collect();
    let mut list = BlockList::new(blocks, 2);
    list.move_selection(2);
    assert_eq!(list.scroll_offset(), 1);
    assert_eq!(
        list.render(),
        vec![
            "  #2 output [success] line-2",
            "> #3 output [success] line-3",
        ]
    );
}
