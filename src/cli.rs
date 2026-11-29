//! Small, deterministic CLI presentation helpers.
//!
//! Keeping help and first-run copy in pure functions makes the interactive shell easy to
//! exercise without a TTY and prevents terminal state from leaking into release evidence.

pub const HELP_TEXT: &str = "termblock commands\n  /help, ?    Show this help\n  /keys       Show keyboard shortcuts\n  /quit       Exit the shell\n\nkeyboard shortcuts\n  Ctrl-D      Exit the shell\n  Ctrl-L      Clear the terminal view\n  Enter       Run the command\n\nfirst run\n  Type a shell command and press Enter. Use /help at any time.\n";

pub const FIRST_RUN_GUIDANCE: &str = "Welcome to termblock.\nType a shell command and press Enter.\nUse /help for commands and /keys for keyboard shortcuts.\nPress Ctrl-D to exit.\n";

/// Returns the stable help screen used by both the CLI and tests.
pub fn help_text() -> &'static str {
    HELP_TEXT
}

/// Returns first-run guidance without timestamps, paths, or host-specific values.
pub fn first_run_guidance() -> &'static str {
    FIRST_RUN_GUIDANCE
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CliCommand {
    Help,
    Quit,
    Continue,
}

/// Recognizes built-in slash commands while leaving all other input to the shell.
pub fn classify_input(input: &str) -> CliCommand {
    match input.trim() {
        "/help" | "?" | "/keys" => CliCommand::Help,
        "/quit" | "/exit" => CliCommand::Quit,
        _ => CliCommand::Continue,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_output_is_exact_and_deterministic() {
        assert_eq!(help_text(), HELP_TEXT);
        assert_eq!(help_text(), "termblock commands\n  /help, ?    Show this help\n  /keys       Show keyboard shortcuts\n  /quit       Exit the shell\n\nkeyboard shortcuts\n  Ctrl-D      Exit the shell\n  Ctrl-L      Clear the terminal view\n  Enter       Run the command\n\nfirst run\n  Type a shell command and press Enter. Use /help at any time.\n");
    }

    #[test]
    fn first_run_guidance_is_stable() {
        assert_eq!(first_run_guidance(), FIRST_RUN_GUIDANCE);
        assert!(!first_run_guidance().contains("/tmp"));
    }

    #[test]
    fn builtins_are_separate_from_shell_commands() {
        assert_eq!(classify_input(" /help "), CliCommand::Help);
        assert_eq!(classify_input("/keys"), CliCommand::Help);
        assert_eq!(classify_input("/exit"), CliCommand::Quit);
        assert_eq!(classify_input("printf /help"), CliCommand::Continue);
    }
}
