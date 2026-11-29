//! Minimal deterministic agent loop for scripted, approval-gated shell actions.

use crate::approval::{Approval, ApprovalError, ApprovalLedger, Plan};
use crate::block::BlockStatus;
use crate::shell::{CommandRunner, ShellSession};
use std::io;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptedAction {
    pub command: String,
    pub response: char,
    pub edited_command: Option<String>,
}

impl ScriptedAction {
    pub fn approve(command: impl Into<String>) -> Self {
        Self {
            command: command.into(),
            response: 'y',
            edited_command: None,
        }
    }

    pub fn deny(command: impl Into<String>) -> Self {
        Self {
            command: command.into(),
            response: 'n',
            edited_command: None,
        }
    }

    pub fn edit(command: impl Into<String>, edited_command: impl Into<String>) -> Self {
        Self {
            command: command.into(),
            response: 'e',
            edited_command: Some(edited_command.into()),
        }
    }
}

#[derive(Debug)]
pub enum AgentError {
    Approval(ApprovalError),
    Runner(io::Error),
    PlanNotApproved,
}

impl From<ApprovalError> for AgentError {
    fn from(error: ApprovalError) -> Self {
        Self::Approval(error)
    }
}

/// Runs a finite, deterministic sequence. Commands reach the runner only after approval.
#[derive(Debug, Default)]
pub struct AgentLoop {
    session: ShellSession,
    ledger: ApprovalLedger,
}

impl AgentLoop {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn ledger(&self) -> &ApprovalLedger {
        &self.ledger
    }

    pub fn session(&self) -> &ShellSession {
        &self.session
    }

    pub fn run<R: CommandRunner>(
        &mut self,
        runner: &mut R,
        actions: impl IntoIterator<Item = ScriptedAction>,
    ) -> Result<(), AgentError> {
        for (round, action) in actions.into_iter().enumerate() {
            let mut approval = Approval::propose(&action.command);
            approval.respond(action.response, action.edited_command)?;
            // An edit is an approval round followed by the scripted confirmation.
            if approval.state == crate::approval::ApprovalState::Edited {
                approval.respond('y', None)?;
            }
            if approval.can_execute() {
                self.session.record_agent(
                    format!("round {round}: approved {}", approval.command),
                    BlockStatus::Running,
                );
                self.ledger.record(
                    &crate::approval::PlanStep {
                        id: round,
                        command: approval.command.clone(),
                    },
                    "approved",
                    "ask approval",
                );
                self.session
                    .run_with(runner, &approval.command)
                    .map_err(AgentError::Runner)?;
                self.ledger.annotate_last(
                    if self
                        .session
                        .blocks()
                        .last()
                        .is_some_and(|block| block.status == BlockStatus::Success)
                    {
                        "ask approval; execution succeeded"
                    } else {
                        "ask approval; execution fault recorded in output block"
                    },
                );
            } else {
                self.session.record_agent(
                    format!("round {round}: denied {}", approval.command),
                    BlockStatus::Error,
                );
                self.ledger.record(
                    &crate::approval::PlanStep {
                        id: round,
                        command: approval.command,
                    },
                    "denied",
                    "ask approval",
                );
            }
        }
        Ok(())
    }

    /// Builds a stable plan without executing any command.
    pub fn plan(commands: impl IntoIterator<Item = impl Into<String>>) -> Plan {
        Plan::new(commands)
    }

    /// Executes a complete approved plan. The gate is checked before the first command.
    pub fn execute_plan<R: CommandRunner>(
        &mut self,
        runner: &mut R,
        plan: &Plan,
    ) -> Result<(), AgentError> {
        if !plan.is_approved() {
            return Err(AgentError::PlanNotApproved);
        }
        for step in &plan.steps {
            self.session.record_agent(
                format!("plan step {} approved: {}", step.id, step.command),
                BlockStatus::Running,
            );
            self.ledger.record(step, "approved", "plan batch gate");
            self.session
                .run_with(runner, &step.command)
                .map_err(AgentError::Runner)?;
            self.ledger.annotate_last(
                if self
                    .session
                    .blocks()
                    .last()
                    .is_some_and(|block| block.status == BlockStatus::Success)
                {
                    "plan batch gate; execution succeeded"
                } else {
                    "plan batch gate; execution fault recorded in output block"
                },
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::{CommandOutput, CommandRunner};

    #[derive(Default)]
    struct Fake {
        commands: Vec<String>,
    }
    impl CommandRunner for Fake {
        fn run(&mut self, command: &str) -> io::Result<CommandOutput> {
            self.commands.push(command.into());
            Ok(CommandOutput {
                status: 0,
                stdout: format!("ran:{command}"),
                stderr: String::new(),
                timed_out: false,
                stdout_truncated: false,
                stderr_truncated: false,
            })
        }
    }

    #[test]
    fn scripted_rounds_execute_only_approved_commands_and_record_agents() {
        let mut agent = AgentLoop::new();
        let mut runner = Fake::default();
        agent
            .run(
                &mut runner,
                [
                    ScriptedAction::approve("printf one"),
                    ScriptedAction::deny("printf two"),
                ],
            )
            .unwrap();
        assert_eq!(runner.commands, vec!["printf one"]);
        assert_eq!(agent.session().blocks().len(), 4);
        assert_eq!(
            agent.session().blocks()[0].kind,
            crate::block::BlockKind::Agent
        );
        assert_eq!(
            agent.session().blocks()[0].text,
            "round 0: approved printf one"
        );
        assert_eq!(
            agent.session().blocks()[3].text,
            "round 1: denied printf two"
        );
    }

    #[test]
    fn edit_then_approve_is_two_deterministic_round_steps() {
        let mut agent = AgentLoop::new();
        let mut runner = Fake::default();
        agent
            .run(&mut runner, [ScriptedAction::edit("unsafe", "printf safe")])
            .unwrap();
        assert_eq!(runner.commands, vec!["printf safe"]);
    }

    #[test]
    fn plan_is_rendered_and_gated_before_batch_execution() {
        let mut agent = AgentLoop::new();
        let mut runner = Fake::default();
        let mut plan = AgentLoop::plan(["printf one", "printf two"]);
        assert_eq!(plan.render(), vec!["0: printf one", "1: printf two"]);
        assert!(matches!(
            agent.execute_plan(&mut runner, &plan),
            Err(AgentError::PlanNotApproved)
        ));
        assert!(runner.commands.is_empty());
        plan.approve();
        agent.execute_plan(&mut runner, &plan).unwrap();
        assert_eq!(runner.commands, vec!["printf one", "printf two"]);
        assert_eq!(agent.ledger().entries().len(), 2);
    }
}
