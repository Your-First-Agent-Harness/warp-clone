//! Deterministic substring search over Block streams and persisted session logs.
//!
//! Search is deliberately literal and case-sensitive. Results retain JSONL order,
//! so the same session always produces the same result sequence.

use crate::block::{Block, BlockKind};
use crate::persistence::{self, ReplayError};
use std::path::Path;

/// Returns blocks whose text contains `query`, in session order.
pub fn search_blocks<'a>(blocks: &'a [Block], query: &str) -> Vec<&'a Block> {
    blocks
        .iter()
        .filter(|block| block.text.contains(query))
        .collect()
}

/// Returns command blocks whose command text contains `query`, in session order.
pub fn search_command_history<'a>(blocks: &'a [Block], query: &str) -> Vec<&'a Block> {
    blocks
        .iter()
        .filter(|block| block.kind == BlockKind::Command && block.text.contains(query))
        .collect()
}

/// Searches every block in a persisted JSONL session log.
pub fn search_block_log(path: impl AsRef<Path>, query: &str) -> Result<Vec<Block>, ReplayError> {
    let blocks = persistence::replay(path)?;
    Ok(search_blocks(&blocks, query).into_iter().cloned().collect())
}

/// Searches command history in a persisted JSONL session log.
pub fn search_command_history_log(
    path: impl AsRef<Path>,
    query: &str,
) -> Result<Vec<Block>, ReplayError> {
    let blocks = persistence::replay(path)?;
    Ok(search_command_history(&blocks, query)
        .into_iter()
        .cloned()
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::BlockStatus;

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
    fn block_search_is_literal_ordered_and_includes_empty_query() {
        let blocks = vec![
            block(0, BlockKind::Command, "echo hello"),
            block(1, BlockKind::Output, "hello world"),
            block(2, BlockKind::Agent, "HELLO"),
        ];
        assert_eq!(
            search_blocks(&blocks, "hello")
                .into_iter()
                .map(|block| block.id)
                .collect::<Vec<_>>(),
            vec![0, 1]
        );
        assert_eq!(search_blocks(&blocks, "").len(), 3);
    }

    #[test]
    fn command_history_excludes_output_and_agent_text() {
        let blocks = vec![
            block(0, BlockKind::Command, "git status"),
            block(1, BlockKind::Output, "git status"),
            block(2, BlockKind::Command, "git log"),
            block(3, BlockKind::Agent, "git status"),
        ];
        assert_eq!(
            search_command_history(&blocks, "git")
                .into_iter()
                .map(|block| block.text.as_str())
                .collect::<Vec<_>>(),
            vec!["git status", "git log"]
        );
    }
}
