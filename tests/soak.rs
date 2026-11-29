//! D027 deterministic long-session soak: one offline mock task with 15 rounds.

use std::io;
use termblock::agent::{AgentLoop, ScriptedAction};
use termblock::shell::{CommandOutput, CommandRunner};

#[derive(Default)]
struct MockRunner {
    commands: Vec<String>,
}

impl CommandRunner for MockRunner {
    fn run(&mut self, command: &str) -> io::Result<CommandOutput> {
        self.commands.push(command.to_owned());
        Ok(CommandOutput {
            status: 0,
            stdout: format!("mock-output:{command}"),
            stderr: String::new(),
            timed_out: false,
            stdout_truncated: false,
            stderr_truncated: false,
        })
    }
}

#[test]
fn deterministic_long_session_completes_fifteen_round_mock_task() {
    const ROUNDS: usize = 15;
    let actions = (0..ROUNDS)
        .map(|round| ScriptedAction::approve(format!("printf round-{round:02}")))
        .collect::<Vec<_>>();
    let expected_commands = actions
        .iter()
        .map(|action| action.command.clone())
        .collect::<Vec<_>>();

    let mut agent = AgentLoop::new();
    let mut runner = MockRunner::default();
    agent.run(&mut runner, actions).unwrap();

    assert_eq!(runner.commands, expected_commands);
    assert_eq!(agent.ledger().entries().len(), ROUNDS);
    assert_eq!(agent.session().blocks().len(), ROUNDS * 3);
    assert_eq!(agent.session().next_block_id(), (ROUNDS * 3) as u64);
    assert!(agent
        .ledger()
        .entries()
        .iter()
        .all(|entry| entry.decision == "approved"));
    assert_eq!(
        agent.ledger().entries().first().map(|entry| entry.step_id),
        Some(0)
    );
    assert_eq!(
        agent.ledger().entries().last().map(|entry| entry.step_id),
        Some(ROUNDS - 1)
    );
}
