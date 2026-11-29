//! Offline chat streaming and natural-language command translation.
//!
//! The transport is deliberately injected: production callers can provide an
//! HTTP adapter later, while tests use [`MockStreamingTransport`] and never
//! need a network or API key.

use crate::fault::{retry, Fault};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatRequest {
    pub model: String,
    pub system: String,
    pub user: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LlmError {
    Transport(String),
    InvalidResponse(String),
}

impl fmt::Display for LlmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Transport(message) => write!(f, "transport error: {message}"),
            Self::InvalidResponse(message) => write!(f, "invalid response: {message}"),
        }
    }
}

impl std::error::Error for LlmError {}

pub trait StreamingTransport {
    fn stream(&mut self, request: &ChatRequest) -> Result<Vec<String>, LlmError>;
}

/// A deterministic, local transport. Chunks are returned in order and each
/// chunk is delivered to the callback by [`StreamingClient::complete`].
#[derive(Clone, Debug)]
pub struct MockStreamingTransport {
    chunks: Vec<String>,
    requests: Vec<ChatRequest>,
    failure: Option<String>,
}

impl MockStreamingTransport {
    pub fn new(chunks: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            chunks: chunks.into_iter().map(Into::into).collect(),
            requests: Vec::new(),
            failure: None,
        }
    }

    pub fn failing(message: impl Into<String>) -> Self {
        Self {
            chunks: Vec::new(),
            requests: Vec::new(),
            failure: Some(message.into()),
        }
    }

    pub fn requests(&self) -> &[ChatRequest] {
        &self.requests
    }
}

impl StreamingTransport for MockStreamingTransport {
    fn stream(&mut self, request: &ChatRequest) -> Result<Vec<String>, LlmError> {
        self.requests.push(request.clone());
        self.failure.as_ref().map_or_else(
            || Ok(self.chunks.clone()),
            |message| Err(LlmError::Transport(message.clone())),
        )
    }
}

pub struct StreamingClient<T> {
    model: String,
    transport: T,
}

impl<T: StreamingTransport> StreamingClient<T> {
    pub fn new(model: impl Into<String>, transport: T) -> Self {
        Self {
            model: model.into(),
            transport,
        }
    }

    pub fn complete<F>(&mut self, prompt: &str, on_chunk: F) -> Result<String, LlmError>
    where
        F: FnMut(&str),
    {
        self.complete_with_retry(prompt, 1, on_chunk)
    }

    /// Retries transient API transport failures without retrying malformed responses.
    pub fn complete_with_retry<F>(
        &mut self,
        prompt: &str,
        max_attempts: usize,
        mut on_chunk: F,
    ) -> Result<String, LlmError>
    where
        F: FnMut(&str),
    {
        let request = ChatRequest {
            model: self.model.clone(),
            system: "Return one shell command and no commentary.".into(),
            user: prompt.into(),
        };
        let result = retry(max_attempts, || {
            self.transport
                .stream(&request)
                .map_err(|error| Fault::ApiFailure(error.to_string()))
        });
        let chunks = result.map_err(|fault| LlmError::Transport(fault.to_string()))?;
        let mut response = String::new();
        for chunk in chunks {
            on_chunk(&chunk);
            response.push_str(&chunk);
        }
        if response.trim().is_empty() {
            return Err(LlmError::InvalidResponse("empty streamed response".into()));
        }
        Ok(response)
    }
}

pub struct CommandPrompt;

impl CommandPrompt {
    pub fn build(request: &str) -> String {
        format!(
            "Translate the request into exactly one safe shell command. Do not execute it.\nRequest: {request}\nReply with JSON: {{\"command\":\"...\"}}"
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedCommand {
    pub command: String,
}

/// Accepts the strict JSON shape, a fenced code block, or a plain one-line
/// answer. This keeps the offline mock useful for scripted model fixtures.
pub fn parse_command_response(response: &str) -> Result<ParsedCommand, LlmError> {
    let trimmed = response.trim();
    let command = if let Ok(value) = serde_json::from_str::<serde_json::Value>(trimmed) {
        value
            .get("command")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
    } else {
        None
    };
    let command = command
        .or_else(|| {
            let without_fence = trimmed
                .strip_prefix("```")
                .and_then(|value| value.strip_suffix("```"));
            without_fence.map(|value| value.trim_start_matches("bash").trim().to_owned())
        })
        .or_else(|| (!trimmed.contains('\n')).then(|| trimmed.to_owned()));
    let command = command.filter(|value| !value.trim().is_empty() && !value.contains('\n'));
    command
        .map(|command| ParsedCommand {
            command: command.trim().to_owned(),
        })
        .ok_or_else(|| LlmError::InvalidResponse("expected one non-empty shell command".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_streams_in_order_and_records_request() {
        let transport = MockStreamingTransport::new(["ec", "ho hi"]);
        let mut client = StreamingClient::new("offline", transport);
        let mut seen = Vec::new();
        let result = client
            .complete("say hi", |chunk| seen.push(chunk.to_owned()))
            .unwrap();
        assert_eq!(result, "echo hi");
        assert_eq!(seen, ["ec", "ho hi"]);
        assert_eq!(client.transport.requests()[0].model, "offline");
    }

    #[test]
    fn parses_json_fence_and_plain_response() {
        assert_eq!(
            parse_command_response(r#"{"command":"ls -la"}"#)
                .unwrap()
                .command,
            "ls -la"
        );
        assert_eq!(
            parse_command_response("```bash\npwd\n```").unwrap().command,
            "pwd"
        );
        assert_eq!(
            parse_command_response("git status").unwrap().command,
            "git status"
        );
        assert!(parse_command_response("one\ntwo").is_err());
    }
}
