//! Fixture-driven command/output coverage for the shell/PTY boundary.

use std::time::Duration;
use termblock::block::BlockStatus;
use termblock::shell::{ProcessRunner, ShellOptions, ShellSession};

struct CommandFixture {
    command: &'static str,
    expected_output: &'static str,
}

#[cfg(unix)]
#[test]
fn fixture_commands_produce_stable_outputs() {
    let fixtures = [
        CommandFixture {
            command: include_str!("fixtures/pty/hello.command").trim_end(),
            expected_output: include_str!("fixtures/pty/hello.output"),
        },
        CommandFixture {
            command: include_str!("fixtures/pty/multiline.command").trim_end(),
            expected_output: include_str!("fixtures/pty/multiline.output"),
        },
    ];

    for fixture in fixtures {
        let mut session = ShellSession::new();
        session
            .run_with_options(
                fixture.command,
                ShellOptions {
                    timeout: Duration::from_secs(1),
                    max_output_bytes: 1024,
                },
            )
            .expect("fixture command should be accepted");
        assert_eq!(session.blocks()[0].status, BlockStatus::Success);
        assert_eq!(session.blocks()[1].text, fixture.expected_output);
    }
}

#[cfg(unix)]
#[test]
fn fixture_command_output_is_repeatable() {
    let command = include_str!("fixtures/pty/hello.command").trim_end();
    let expected = include_str!("fixtures/pty/hello.output");
    let mut runner = ProcessRunner;

    for _ in 0..3 {
        let output = termblock::shell::CommandRunner::run_with_options(
            &mut runner,
            command,
            ShellOptions {
                timeout: Duration::from_secs(1),
                max_output_bytes: 1024,
            },
        )
        .expect("fixture command should run");
        assert_eq!(output.status, 0);
        assert_eq!(output.stdout, expected);
        assert!(output.stderr.is_empty());
        assert!(!output.timed_out);
        assert!(!output.stdout_truncated);
    }
}
