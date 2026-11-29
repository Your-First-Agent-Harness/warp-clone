//! Deterministic, terminal-independent Block list presentation state.

use crate::block::{Block, BlockKind, BlockStatus};
use std::borrow::Cow;

/// Hard upper bound for one rendered viewport. Rendering remains virtualized even
/// when a caller accidentally supplies an unbounded terminal height.
pub const MAX_VIEWPORT_ROWS: usize = 256;

/// A deterministic, terminal-independent snapshot of a tool invocation in an agent Block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolState {
    Pending,
    Running,
    Success,
    Error,
}

impl ToolState {
    fn name(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Success => "success",
            Self::Error => "error",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolRenderState {
    pub name: String,
    pub state: ToolState,
    pub detail: String,
}

/// Text model for an incrementally streamed markdown response.
///
/// The model intentionally keeps source text intact: a partial markdown token is
/// valid state, and rendering never depends on terminal width or wall-clock time.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MarkdownTextModel {
    source: String,
}

impl MarkdownTextModel {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn append(&mut self, delta: &str) {
        self.source.push_str(delta);
    }

    pub fn set(&mut self, text: impl Into<String>) {
        self.source = text.into();
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    /// Produces stable text rows. Markdown markers are kept so streaming and
    /// completed output have the same representation.
    pub fn render(&self) -> Vec<String> {
        self.source.split('\n').map(str::to_owned).collect()
    }
}

/// Mutable presentation state for one agent Block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentBlockRenderState {
    pub markdown: MarkdownTextModel,
    pub status: BlockStatus,
    pub streaming: bool,
    spinner_tick: usize,
    tools: Vec<ToolRenderState>,
}

impl AgentBlockRenderState {
    pub fn new() -> Self {
        Self {
            markdown: MarkdownTextModel::new(),
            status: BlockStatus::Running,
            streaming: true,
            spinner_tick: 0,
            tools: Vec::new(),
        }
    }

    pub fn push_markdown(&mut self, delta: &str) {
        self.markdown.append(delta);
    }

    pub fn set_status(&mut self, status: BlockStatus) {
        self.status = status;
        self.streaming = status == BlockStatus::Running;
    }

    pub fn set_streaming(&mut self, streaming: bool) {
        self.streaming = streaming;
    }

    /// Advances the spinner by one deterministic frame. No clock is consulted.
    pub fn advance_spinner(&mut self) {
        self.spinner_tick = self.spinner_tick.wrapping_add(1);
    }

    pub fn set_tool(
        &mut self,
        name: impl Into<String>,
        state: ToolState,
        detail: impl Into<String>,
    ) {
        let name = name.into();
        if let Some(tool) = self.tools.iter_mut().find(|tool| tool.name == name) {
            tool.state = state;
            tool.detail = detail.into();
        } else {
            self.tools.push(ToolRenderState {
                name,
                state,
                detail: detail.into(),
            });
        }
    }

    pub fn tools(&self) -> &[ToolRenderState] {
        &self.tools
    }

    pub fn spinner(&self) -> &'static str {
        ["|", "/", "-", "\\"][self.spinner_tick % 4]
    }

    /// Renders the state as deterministic text rows suitable for a TUI adapter.
    pub fn render(&self) -> Vec<String> {
        let mut rows = self.markdown.render();
        if self.streaming {
            rows.push(format!("{} streaming", self.spinner()));
        }
        rows.extend(self.tools.iter().map(|tool| {
            if tool.detail.is_empty() {
                format!("tool {} [{}]", tool.name, tool.state.name())
            } else {
                format!("tool {} [{}] {}", tool.name, tool.state.name(), tool.detail)
            }
        }));
        rows
    }
}

impl Default for AgentBlockRenderState {
    fn default() -> Self {
        Self::new()
    }
}

/// State and formatting model for a scrollable list of Blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockList<'a> {
    blocks: Cow<'a, [Block]>,
    selected: usize,
    scroll_offset: usize,
    viewport_height: usize,
}

impl<'a> BlockList<'a> {
    /// Builds a virtualized list from owned Blocks.
    pub fn new(blocks: Vec<Block>, viewport_height: usize) -> Self {
        Self::from_cow(Cow::Owned(blocks), viewport_height)
    }

    /// Builds a virtualized list without copying a session's entire Block store.
    pub fn from_slice(blocks: &'a [Block], viewport_height: usize) -> Self {
        Self::from_cow(Cow::Borrowed(blocks), viewport_height)
    }

    fn from_cow(blocks: Cow<'a, [Block]>, viewport_height: usize) -> Self {
        Self {
            blocks,
            selected: 0,
            scroll_offset: 0,
            viewport_height: viewport_height.min(MAX_VIEWPORT_ROWS),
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
    fn streaming_markdown_spinner_and_tools_render_deterministically() {
        let mut state = AgentBlockRenderState::new();
        state.push_markdown("## Answer\npartial **mark");
        state.set_tool("shell", ToolState::Running, "printf hi");
        assert_eq!(
            state.render(),
            vec![
                "## Answer",
                "partial **mark",
                "| streaming",
                "tool shell [running] printf hi",
            ]
        );
        state.advance_spinner();
        state.push_markdown("down**");
        state.set_tool("shell", ToolState::Success, "done");
        state.set_status(BlockStatus::Success);
        assert_eq!(
            state.render(),
            vec![
                "## Answer",
                "partial **markdown**",
                "tool shell [success] done",
            ]
        );
    }

    #[test]
    fn empty_markdown_still_has_one_stable_row() {
        let mut state = AgentBlockRenderState::new();
        assert_eq!(state.markdown.render(), vec![""]);
        state.set_streaming(false);
        assert_eq!(state.render(), vec![""]);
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

    #[test]
    fn hundred_thousand_blocks_render_only_the_capped_viewport() {
        let blocks: Vec<_> = (0..100_000).map(|id| block(id, "stable output")).collect();
        let mut list = BlockList::from_slice(blocks.as_slice(), usize::MAX);
        assert_eq!(list.blocks().len(), 100_000);
        assert_eq!(list.render().len(), MAX_VIEWPORT_ROWS);
        list.set_selected(99_999);
        let rows = list.render();
        assert_eq!(rows.len(), MAX_VIEWPORT_ROWS);
        assert_eq!(rows[0], "  #99744 output [success] stable output");
        assert_eq!(
            rows[MAX_VIEWPORT_ROWS - 1],
            "> #99999 output [success] stable output"
        );
    }
}
