use std::fs;
use termblock::block::{Block, BlockKind, BlockStatus};
use termblock::search::{search_block_log, search_command_history_log};
use termblock::shell::ShellSession;

fn block(id: u64, kind: BlockKind, text: &str) -> Block {
    Block {
        id,
        kind,
        timestamp_ms: 1_700_000_000_000 + id as u128,
        text: text.into(),
        status: BlockStatus::Success,
    }
}

#[test]
fn session_api_and_jsonl_search_are_deterministic() {
    let blocks = vec![
        block(0, BlockKind::Command, "cargo test search"),
        block(1, BlockKind::Output, "search passed"),
        block(2, BlockKind::Command, "git status"),
    ];
    let session = ShellSession::from_blocks(blocks.clone());
    assert_eq!(
        session
            .search_command_history("search")
            .iter()
            .map(|block| block.id)
            .collect::<Vec<_>>(),
        vec![0]
    );
    assert_eq!(
        session
            .search("search")
            .iter()
            .map(|block| block.id)
            .collect::<Vec<_>>(),
        vec![0, 1]
    );

    let path = std::env::temp_dir().join(format!("termblock-search-{}.jsonl", std::process::id()));
    let contents = blocks
        .iter()
        .map(|block| serde_json::to_string(block).unwrap())
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(&path, format!("{contents}\n")).unwrap();
    assert_eq!(
        search_block_log(&path, "search").unwrap(),
        vec![blocks[0].clone(), blocks[1].clone()]
    );
    assert_eq!(
        search_command_history_log(&path, "git").unwrap(),
        vec![blocks[2].clone()]
    );
    fs::remove_file(path).unwrap();
}
