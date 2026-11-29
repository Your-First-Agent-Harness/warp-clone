//! Deterministic approval state machines for Ask and Plan modes.

use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApprovalPolicy {
    Ask,
    Plan,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanStep {
    pub id: usize,
    pub command: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    pub steps: Vec<PlanStep>,
    approved: bool,
}

impl Plan {
    pub fn new(commands: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            steps: commands
                .into_iter()
                .enumerate()
                .map(|(id, command)| PlanStep {
                    id,
                    command: command.into(),
                })
                .collect(),
            approved: false,
        }
    }

    pub fn approve(&mut self) {
        self.approved = true;
    }

    pub fn is_approved(&self) -> bool {
        self.approved
    }

    /// Stable, human-readable plan output; no timestamps or process data are included.
    pub fn render(&self) -> Vec<String> {
        self.steps
            .iter()
            .map(|step| format!("{}: {}", step.id, step.command))
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub step_id: usize,
    pub command: String,
    pub decision: String,
    pub evidence: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalLedger {
    entries: Vec<LedgerEntry>,
}

impl ApprovalLedger {
    pub fn entries(&self) -> &[LedgerEntry] {
        &self.entries
    }

    pub fn record(&mut self, step: &PlanStep, decision: &str, evidence: &str) {
        self.entries.push(LedgerEntry {
            step_id: step.id,
            command: step.command.clone(),
            decision: decision.into(),
            evidence: evidence.into(),
        });
    }

    pub fn annotate_last(&mut self, evidence: &str) {
        if let Some(entry) = self.entries.last_mut() {
            entry.evidence = evidence.into();
        }
    }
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
    fn plan_numbers_steps_and_requires_explicit_gate() {
        let mut plan = Plan::new(["one", "two"]);
        assert_eq!(plan.render(), vec!["0: one", "1: two"]);
        assert!(!plan.is_approved());
        plan.approve();
        assert!(plan.is_approved());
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
