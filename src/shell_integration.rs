//! Shell integration events from OSC 133, with a conservative prompt heuristic fallback.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShellEvent {
    PromptStart,
    CommandStart { command: Option<String> },
    CommandEnd { status: Option<i32> },
    CommandFinished { duration_ms: Option<u64> },
    Output(String),
}

#[derive(Debug, Default)]
pub struct Osc133Parser {
    buffer: String,
}

impl Osc133Parser {
    pub fn new() -> Self {
        Self::default()
    }

    /// Parse a chunk of terminal output. Incomplete escape sequences are retained.
    pub fn feed(&mut self, input: &str) -> Vec<ShellEvent> {
        self.buffer.push_str(input);
        let mut events = Vec::new();
        loop {
            let Some(start) = self.buffer.find("\u{1b}]133;") else {
                if !self.buffer.is_empty() {
                    events.push(ShellEvent::Output(std::mem::take(&mut self.buffer)));
                }
                break;
            };
            if start > 0 {
                events.push(ShellEvent::Output(self.buffer[..start].to_owned()));
                self.buffer.drain(..start);
            }
            let body_start = "\u{1b}]133;".len();
            let tail = &self.buffer[body_start..];
            let (end, terminator_len) = match (tail.find('\u{7}'), tail.find("\u{1b}\\")) {
                (None, None) => break,
                (Some(bel), None) => (bel, 1),
                (None, Some(st)) => (st, 2),
                (Some(bel), Some(st)) => {
                    if bel < st {
                        (bel, 1)
                    } else {
                        (st, 2)
                    }
                }
            };
            let payload = tail[..end].to_owned();
            self.buffer.drain(..body_start + end + terminator_len);
            if let Some(event) = marker_event(&payload) {
                events.push(event);
            }
        }
        events
    }

    /// Flush plain text left in the parser. Normally used at end of a PTY stream.
    pub fn finish(&mut self) -> Vec<ShellEvent> {
        if self.buffer.is_empty() {
            Vec::new()
        } else {
            vec![ShellEvent::Output(std::mem::take(&mut self.buffer))]
        }
    }
}

fn marker_event(payload: &str) -> Option<ShellEvent> {
    let mut parts = payload.split(';');
    match parts.next()? {
        "A" => Some(ShellEvent::PromptStart),
        "B" => Some(ShellEvent::CommandStart { command: None }),
        "C" => Some(ShellEvent::CommandEnd {
            status: parts.next().and_then(|s| s.parse().ok()),
        }),
        "D" => Some(ShellEvent::CommandFinished {
            duration_ms: parts.next().and_then(|s| s.parse().ok()),
        }),
        _ => None,
    }
}

/// Classify a line when the shell has no OSC 133 integration enabled.
/// This intentionally recognizes only common prompt suffixes to avoid treating
/// ordinary output as commands.
pub fn heuristic_line(line: &str) -> Vec<ShellEvent> {
    let trimmed = line.trim_end_matches(['\r', '\n']);
    let Some(index) = prompt_index(trimmed) else {
        return vec![ShellEvent::Output(line.to_owned())];
    };
    let command = trimmed[index + 2..].trim();
    vec![
        ShellEvent::PromptStart,
        ShellEvent::CommandStart {
            command: (!command.is_empty()).then(|| command.to_owned()),
        },
    ]
}

fn prompt_index(line: &str) -> Option<usize> {
    ["$ ", "# ", "% ", "> "]
        .iter()
        .filter_map(|suffix| line.rfind(suffix))
        .max()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bel_markers_and_payload() {
        let mut parser = Osc133Parser::new();
        assert_eq!(
            parser.feed("out\x1b]133;A\x07"),
            vec![ShellEvent::Output("out".into()), ShellEvent::PromptStart]
        );
        assert_eq!(
            parser.feed("\x1b]133;B\x07echo hi\x1b]133;C;7\x07"),
            vec![
                ShellEvent::CommandStart { command: None },
                ShellEvent::Output("echo hi".into()),
                ShellEvent::CommandEnd { status: Some(7) }
            ]
        );
    }

    #[test]
    fn supports_split_st_terminated_marker() {
        let mut parser = Osc133Parser::new();
        assert!(parser.feed("\x1b]133;D;12\x1b").is_empty());
        assert_eq!(
            parser.feed("\\"),
            vec![ShellEvent::CommandFinished {
                duration_ms: Some(12)
            }]
        );
    }

    #[test]
    fn heuristic_is_conservative() {
        assert_eq!(
            heuristic_line("alice@host:~$ echo hi\n"),
            vec![
                ShellEvent::PromptStart,
                ShellEvent::CommandStart {
                    command: Some("echo hi".into())
                }
            ]
        );
        assert_eq!(
            heuristic_line("ordinary output\n"),
            vec![ShellEvent::Output("ordinary output\n".into())]
        );
    }
}
