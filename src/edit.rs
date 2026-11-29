//! CWD-bounded, exact-match file editing with deterministic diff previews.

use crate::block::{Block, BlockKind, BlockStatus};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditRequest {
    pub path: PathBuf,
    pub old_text: String,
    pub new_text: String,
}

impl EditRequest {
    pub fn new(
        path: impl Into<PathBuf>,
        old_text: impl Into<String>,
        new_text: impl Into<String>,
    ) -> Self {
        Self {
            path: path.into(),
            old_text: old_text.into(),
            new_text: new_text.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditResult {
    pub path: PathBuf,
    pub diff: String,
    pub preview: Block,
    content: String,
}

#[derive(Debug)]
pub enum EditError {
    Io(io::Error),
    OutsideCwd { path: PathBuf },
    NotUnique { matches: usize },
}

impl std::fmt::Display for EditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "edit file: {error}"),
            Self::OutsideCwd { path } => write!(f, "path outside cwd: {}", path.display()),
            Self::NotUnique { matches } => {
                write!(f, "replacement must match exactly once (found {matches})")
            }
        }
    }
}
impl std::error::Error for EditError {}
impl From<io::Error> for EditError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

#[derive(Debug, Clone)]
pub struct EditTool {
    cwd: PathBuf,
}

impl EditTool {
    pub fn new(cwd: impl AsRef<Path>) -> io::Result<Self> {
        Ok(Self {
            cwd: fs::canonicalize(cwd)?,
        })
    }

    pub fn cwd(&self) -> &Path {
        &self.cwd
    }

    /// Produces the same preview as `apply`, without changing the file.
    pub fn preview(&self, request: &EditRequest) -> Result<Block, EditError> {
        Ok(self.prepare(request)?.preview)
    }

    pub fn apply(&self, request: &EditRequest) -> Result<EditResult, EditError> {
        let prepared = self.prepare(request)?;
        let target = self.resolve(&request.path)?;
        fs::write(target, prepared.content.as_bytes())?;
        Ok(prepared)
    }

    fn prepare(&self, request: &EditRequest) -> Result<EditResult, EditError> {
        let target = self.resolve(&request.path)?;
        let original = fs::read_to_string(&target)?;
        let matches = original.match_indices(&request.old_text).count();
        if matches != 1 {
            return Err(EditError::NotUnique { matches });
        }
        let updated = original.replacen(&request.old_text, &request.new_text, 1);
        let display = target
            .strip_prefix(&self.cwd)
            .unwrap_or(&target)
            .display()
            .to_string();
        let diff = unified_diff(&display, &original, &updated);
        let preview = Block::new(0, BlockKind::Agent, diff.clone()).finish(BlockStatus::Running);
        Ok(EditResult {
            path: target,
            diff,
            preview,
            content: updated,
        })
    }

    fn resolve(&self, path: &Path) -> Result<PathBuf, EditError> {
        let candidate = if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.cwd.join(path)
        };
        let resolved = fs::canonicalize(&candidate)?;
        if resolved == self.cwd || !resolved.starts_with(&self.cwd) {
            return Err(EditError::OutsideCwd { path: candidate });
        }
        Ok(resolved)
    }
}

fn unified_diff(path: &str, old: &str, new: &str) -> String {
    let old_lines = old.lines().count().max(1);
    let new_lines = new.lines().count().max(1);
    let mut output = format!("--- {path}\n+++ {path}\n@@ -1,{old_lines} +1,{new_lines} @@\n");
    for line in old.lines() {
        output.push('-');
        output.push_str(line);
        output.push('\n');
    }
    for line in new.lines() {
        output.push('+');
        output.push_str(line);
        output.push('\n');
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static FIXTURE_ID: AtomicU64 = AtomicU64::new(0);

    fn fixture() -> (PathBuf, EditTool) {
        let root = std::env::temp_dir().join(format!(
            "termblock-edit-{}-{}",
            std::process::id(),
            FIXTURE_ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("note.txt"), "alpha\nbeta\n").unwrap();
        let tool = EditTool::new(&root).unwrap();
        (root, tool)
    }

    #[test]
    fn applies_unique_replacement_and_returns_preview_block() {
        let (root, tool) = fixture();
        let result = tool
            .apply(&EditRequest::new("note.txt", "beta", "gamma"))
            .unwrap();
        assert_eq!(
            fs::read_to_string(root.join("note.txt")).unwrap(),
            "alpha\ngamma\n"
        );
        assert_eq!(result.preview.kind, BlockKind::Agent);
        assert_eq!(result.preview.status, BlockStatus::Running);
        assert_eq!(
            result.diff,
            "--- note.txt\n+++ note.txt\n@@ -1,2 +1,2 @@\n-alpha\n-beta\n+alpha\n+gamma\n"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rejects_non_unique_and_outside_paths_without_mutation() {
        let (root, tool) = fixture();
        let before = fs::read_to_string(root.join("note.txt")).unwrap();
        assert!(matches!(
            tool.apply(&EditRequest::new("note.txt", "a", "x")),
            Err(EditError::NotUnique { matches: 3 })
        ));
        assert!(matches!(
            tool.apply(&EditRequest::new("../outside", "a", "x")),
            Err(EditError::Io(_)) | Err(EditError::OutsideCwd { .. })
        ));
        assert_eq!(fs::read_to_string(root.join("note.txt")).unwrap(), before);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn preview_is_non_mutating_and_deterministic() {
        let (root, tool) = fixture();
        let request = EditRequest::new("note.txt", "beta", "delta");
        let first = tool.preview(&request).unwrap();
        let second = tool.preview(&request).unwrap();
        assert_eq!(first.text, second.text);
        assert_eq!(
            fs::read_to_string(root.join("note.txt")).unwrap(),
            "alpha\nbeta\n"
        );
        fs::remove_dir_all(root).unwrap();
    }
}
