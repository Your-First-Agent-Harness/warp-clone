//! Session lifecycle and deterministic resume from a Block JSONL log.

use crate::block::Block;
use crate::persistence::{BlockLog, ReplayError};
use crate::shell::ShellSession;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum SessionError {
    Io(io::Error),
    Replay(ReplayError),
}

impl std::fmt::Display for SessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "session I/O: {error}"),
            Self::Replay(error) => write!(f, "session replay: {error}"),
        }
    }
}

impl std::error::Error for SessionError {}

/// Owns the append-only log and its in-memory shell session.
#[derive(Debug)]
pub struct SessionManager {
    path: PathBuf,
    log: BlockLog,
    session: ShellSession,
}

impl SessionManager {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, SessionError> {
        let path = path.as_ref().to_path_buf();
        let blocks = if path.exists() {
            crate::persistence::replay(&path).map_err(SessionError::Replay)?
        } else {
            Vec::new()
        };
        let log = BlockLog::open(&path).map_err(SessionError::Io)?;
        Ok(Self {
            path,
            log,
            session: ShellSession::from_blocks(blocks),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn session(&self) -> &ShellSession {
        &self.session
    }

    pub fn append(&mut self, block: Block) -> Result<(), SessionError> {
        self.log
            .append(&block)
            .map_err(|error| SessionError::Io(io::Error::other(error)))?;
        self.session = ShellSession::from_blocks(
            self.session
                .blocks()
                .iter()
                .cloned()
                .chain(std::iter::once(block))
                .collect(),
        );
        Ok(())
    }

    pub fn resume(path: impl AsRef<Path>) -> Result<ShellSession, SessionError> {
        let blocks = crate::persistence::replay(path).map_err(SessionError::Replay)?;
        Ok(ShellSession::from_blocks(blocks))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::{BlockKind, BlockStatus};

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
    fn restart_resume_restores_blocks_and_continues_ids() {
        let path =
            std::env::temp_dir().join(format!("termblock-resume-{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&path);
        {
            let mut manager = SessionManager::open(&path).unwrap();
            manager.append(block(0, "first")).unwrap();
            manager.append(block(1, "second")).unwrap();
        }
        let resumed = SessionManager::resume(&path).unwrap();
        assert_eq!(resumed.blocks().len(), 2);
        assert_eq!(resumed.blocks()[1].text, "second");
        assert_eq!(resumed.next_block_id(), 2);
        std::fs::remove_file(path).unwrap();
    }
}
