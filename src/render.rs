//! Deterministic, terminal-independent Block list presentation state.

use crate::block::{Block, BlockKind, BlockStatus};

/// State and formatting model for a scrollable list of Blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockList {
    blocks: Vec<Block>,
    selected: usize,
    scroll_offset: usize,
    viewport_height: usize,
}

impl BlockList {
    pub fn new(blocks: Vec<Block>, viewport_height: usize) -> Self {
        Self {
            blocks,
            selected: 0,
            scroll_offset: 0,
            viewport_height,
        }
    }

    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    pub fn selected(&self) -> Option<usize> {
        (!self.blocks.is_empty()).then_some(self.selected)
    }

    pub fn scroll_offset(&self) -> usize {
        self.scroll_offset
    }

    pub fn set_selected(&mut self, index: usize) {
        if self.blocks.is_empty() {
            self.selected = 0;
            self.scroll_offset = 0;
            return;
        }
        self.selected = index.min(self.blocks.len() - 1);
        self.keep_selected_visible();
    }

    pub fn move_selection(&mut self, delta: isize) {
        let Some(last) = self.blocks.len().checked_sub(1) else {
            return;
        };
        let next = self.selected.saturating_add_signed(delta).min(last);
        self.set_selected(next);
    }

    pub fn scroll_by(&mut self, delta: isize) {
        let max_offset = self.max_scroll_offset();
        self.scroll_offset = self
            .scroll_offset
            .saturating_add_signed(delta)
            .min(max_offset);
    }

    pub fn scroll_to_top(&mut self) {
        self.scroll_offset = 0;
    }

    pub fn scroll_to_bottom(&mut self) {
        self.scroll_offset = self.max_scroll_offset();
    }

    /// Returns exactly the rows currently visible, in stable order.
    pub fn render(&self) -> Vec<String> {
        self.blocks
            .iter()
            .enumerate()
            .skip(self.scroll_offset)
            .take(self.viewport_height)
            .map(|(index, block)| format_block(block, index == self.selected))
            .collect()
    }

    fn max_scroll_offset(&self) -> usize {
        self.blocks.len().saturating_sub(self.viewport_height)
    }

    fn keep_selected_visible(&mut self) {
        if self.viewport_height == 0 {
            self.scroll_offset = 0;
        } else if self.selected < self.scroll_offset {
            self.scroll_offset = self.selected;
        } else {
            let end = self.scroll_offset + self.viewport_height;
            if self.selected >= end {
                self.scroll_offset = self.selected + 1 - self.viewport_height;
            }
            self.scroll_offset = self.scroll_offset.min(self.max_scroll_offset());
        }
    }
}

/// Formats one Block without wall-clock data or terminal-dependent styling.
pub fn format_block(block: &Block, selected: bool) -> String {
    let marker = if selected { ">" } else { " " };
    format!(
        "{marker} #{id} {kind} [{status}] {text}",
        id = block.id,
        kind = kind_name(block.kind),
        status = status_name(block.status),
        text = block.text.replace('\n', "\\n"),
    )
}

fn kind_name(kind: BlockKind) -> &'static str {
    match kind {
        BlockKind::Command => "command",
        BlockKind::Output => "output",
        BlockKind::Agent => "agent",
    }
}

fn status_name(status: BlockStatus) -> &'static str {
    match status {
        BlockStatus::Running => "running",
        BlockStatus::Success => "success",
        BlockStatus::Error => "error",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(id: u64, text: &str) -> Block {
        Block {
            id,
            kind: BlockKind::Output,
            timestamp_ms: 1_700_000_000_000 + id as u128,
            text: text.into(),
            status: BlockStatus::Success,
        }
    }

    #[test]
    fn formatting_is_deterministic_and_escapes_newlines() {
        assert_eq!(
            format_block(&block(7, "hello\nworld"), true),
            "> #7 output [success] hello\\nworld"
        );
        assert_eq!(
            format_block(&block(7, "hello"), false),
            "  #7 output [success] hello"
        );
    }

    #[test]
    fn selection_clamps_and_keeps_selected_row_visible() {
        let mut list = BlockList::new((1..=4).map(|id| block(id, "x")).collect(), 2);
        list.set_selected(99);
        assert_eq!(list.selected(), Some(3));
        assert_eq!(list.scroll_offset(), 2);
        assert_eq!(list.render()[1], "> #4 output [success] x");
        list.move_selection(-3);
        assert_eq!(list.selected(), Some(0));
        assert_eq!(list.scroll_offset(), 0);
    }

    #[test]
    fn scrolling_is_clamped_and_render_order_is_stable() {
        let mut list = BlockList::new((1..=3).map(|id| block(id, "x")).collect(), 2);
        list.scroll_by(99);
        assert_eq!(list.scroll_offset(), 1);
        assert_eq!(list.render()[0], "  #2 output [success] x");
        list.scroll_by(-99);
        assert_eq!(list.scroll_offset(), 0);
        assert_eq!(list.render()[0], "> #1 output [success] x");
    }
}
