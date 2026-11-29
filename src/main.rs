//! termblock 二进制入口(Day 1 骨架)。
//!
//! `--selftest`:无 TTY 自检,供 CI 使用;
//! `hello`(默认):打印一个文本版 hello Block,D6 起替换为 ratatui 渲染。

use termblock::block::{Block, BlockKind, BlockStatus};
use termblock::shell::ShellSession;

fn main() {
    let arg = std::env::args().nth(1);
    match arg.as_deref() {
        Some("--selftest") => {
            let block = Block::new(0, BlockKind::Agent, "selftest").finish(BlockStatus::Success);
            assert_eq!(block.status, BlockStatus::Success);
            println!("termblock selftest OK");
        }
        _ => run_shell(),
    }
}

fn run_shell() {
    let mut session = ShellSession::new();
    println!("termblock shell (enter commands; Ctrl-D to exit)");
    let stdin = std::io::stdin();
    loop {
        print!("termblock> ");
        use std::io::Write;
        std::io::stdout().flush().expect("stdout flush");
        let mut command = String::new();
        if stdin.read_line(&mut command).expect("stdin read") == 0 {
            break;
        }
        let command = command.trim_end();
        if command.is_empty() {
            continue;
        }
        if let Err(error) = session.run(command) {
            eprintln!("shell error: {error}");
            continue;
        }
        for line in session.render(2) {
            println!("{line}");
        }
    }
}
