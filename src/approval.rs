//! Deterministic Ask-mode approval state machine.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalState {
    Proposed,
    Edited,
    Approved,
    Denied,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Approval {
    pub command: String,
    pub state: ApprovalState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApprovalError {
    InvalidResponse,
    TerminalState,
}

impl Approval {
    pub fn propose(command: impl Into<String>) -> Self {
        Self {
            command: command.into(),
            state: ApprovalState::Proposed,
        }
    }

    pub fn respond(
        &mut self,
        response: char,
        edited_command: Option<String>,
    ) -> Result<(), ApprovalError> {
        if !matches!(self.state, ApprovalState::Proposed | ApprovalState::Edited) {
            return Err(ApprovalError::TerminalState);
        }
        match response.to_ascii_lowercase() {
            'y' => {
                self.state = ApprovalState::Approved;
                Ok(())
            }
            'n' => {
                self.state = ApprovalState::Denied;
                Ok(())
            }
            'e' => {
                let command = edited_command.ok_or(ApprovalError::InvalidResponse)?;
                if command.trim().is_empty() {
                    return Err(ApprovalError::InvalidResponse);
                }
                self.command = command;
                self.state = ApprovalState::Edited;
                Ok(())
            }
            _ => Err(ApprovalError::InvalidResponse),
        }
    }

    pub fn can_execute(&self) -> bool {
        self.state == ApprovalState::Approved
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ask_mode_supports_edit_then_approve() {
        let mut approval = Approval::propose("rm -i file");
        approval.respond('e', Some("printf safe".into())).unwrap();
        assert_eq!(approval.command, "printf safe");
        approval.respond('y', None).unwrap();
        assert!(approval.can_execute());
    }
    #[test]
    fn deny_and_invalid_are_fail_closed() {
        let mut approval = Approval::propose("danger");
        assert_eq!(
            approval.respond('x', None),
            Err(ApprovalError::InvalidResponse)
        );
        approval.respond('n', None).unwrap();
        assert!(!approval.can_execute());
        assert_eq!(
            approval.respond('y', None),
            Err(ApprovalError::TerminalState)
        );
    }
}
