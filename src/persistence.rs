//! Append-only JSONL persistence for a session's Blocks.

use crate::block::Block;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct BlockLog {
    path: PathBuf,
    file: File,
}

impl BlockLog {
    /// Opens or creates a log, preserving existing records for replay.
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref().to_path_buf();
        let file = OpenOptions::new().create(true).append(true).open(&path)?;
        Ok(Self { path, file })
    }

    pub fn append(&mut self, block: &Block) -> Result<(), AppendError> {
        serde_json::to_writer(&mut self.file, block).map_err(AppendError::Serialize)?;
        self.file.write_all(b"\n").map_err(AppendError::Io)?;
        self.file.flush().map_err(AppendError::Io)
    }

    pub fn replay(&self) -> Result<Vec<Block>, ReplayError> {
        replay(&self.path)
    }
}

#[derive(Debug)]
pub enum AppendError {
    Serialize(serde_json::Error),
    Io(io::Error),
}

impl std::fmt::Display for AppendError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Serialize(error) => write!(f, "serialize block: {error}"),
            Self::Io(error) => write!(f, "write block log: {error}"),
        }
    }
}

impl std::error::Error for AppendError {}

#[derive(Debug)]
pub enum ReplayError {
    Io(io::Error),
    InvalidRecord {
        line: usize,
        source: serde_json::Error,
    },
}

impl std::fmt::Display for ReplayError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "read block log: {error}"),
            Self::InvalidRecord { line, source } => {
                write!(f, "invalid block at line {line}: {source}")
            }
        }
    }
}

impl std::error::Error for ReplayError {}

pub fn replay(path: impl AsRef<Path>) -> Result<Vec<Block>, ReplayError> {
    let file = File::open(path).map_err(ReplayError::Io)?;
    BufReader::new(file)
        .lines()
        .enumerate()
        .map(|(index, line)| {
            let line = line.map_err(ReplayError::Io)?;
            serde_json::from_str(&line).map_err(|source| ReplayError::InvalidRecord {
                line: index + 1,
                source,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::{BlockKind, BlockStatus};

    #[test]
    fn append_and_replay_preserves_order_and_values() {
        let path = std::env::temp_dir().join(format!("termblock-{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let first = Block {
            id: 1,
            kind: BlockKind::Command,
            timestamp_ms: 1_700_000_000_000,
            text: "echo hello".into(),
            status: BlockStatus::Success,
        };
        let second = Block {
            id: 2,
            kind: BlockKind::Output,
            timestamp_ms: 1_700_000_000_001,
            text: "hello".into(),
            status: BlockStatus::Running,
        };
        {
            let mut log = BlockLog::open(&path).unwrap();
            log.append(&first).unwrap();
            log.append(&second).unwrap();
            assert_eq!(log.replay().unwrap(), vec![first.clone(), second.clone()]);
        }
        let mut reopened = BlockLog::open(&path).unwrap();
        reopened.append(&first).unwrap();
        assert_eq!(
            reopened.replay().unwrap(),
            vec![first.clone(), second, first]
        );
        let contents = std::fs::read_to_string(&path).unwrap();
        assert_eq!(contents.lines().count(), 3);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn replay_reports_bad_line_number() {
        let path = std::env::temp_dir().join(format!("termblock-bad-{}.jsonl", std::process::id()));
        let valid = serde_json::to_string(&Block {
            id: 1,
            kind: BlockKind::Output,
            timestamp_ms: 1_700_000_000_000,
            text: "ok".into(),
            status: BlockStatus::Running,
        })
        .unwrap();
        std::fs::write(&path, format!("{valid}\nnot json\n")).unwrap();
        assert!(matches!(
            replay(&path),
            Err(ReplayError::InvalidRecord { line: 2, .. })
        ));
        std::fs::remove_file(path).unwrap();
    }
}
