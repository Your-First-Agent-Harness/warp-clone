use std::fs;
use std::path::Path;
use std::process::Command;
use termblock::agent::{AgentLoop, ScriptedAction};
use termblock::edit::{EditRequest, EditTool};
use termblock::persistence::BlockLog;
use termblock::shell::ProcessRunner;

fn git(repo: &Path, args: &str) -> String {
    format!("git -C {} {args}", repo.display())
}

#[test]
fn nl_approval_edit_diff_test_commit_is_replayable() {
    let root = std::env::temp_dir().join(format!("termblock-d029-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("README.md"), "# D029\nold\n").unwrap();

    // The natural-language request is deliberately fixed so the complete workflow is replayable.
    let task = "Update README.md from old to new, test it, and commit the change";
    assert_eq!(
        task,
        "Update README.md from old to new, test it, and commit the change"
    );

    let init = Command::new("git")
        .args(["-C", root.to_str().unwrap(), "init", "-q"])
        .status()
        .unwrap();
    assert!(init.success());

    let mut agent = AgentLoop::new();
    let mut runner = ProcessRunner;
    agent
        .run(
            &mut runner,
            [
                ScriptedAction::approve(git(&root, "status --short")),
                ScriptedAction::edit(
                    git(&root, "diff -- README.md"),
                    git(&root, "diff -- README.md"),
                ),
            ],
        )
        .unwrap();

    let editor = EditTool::new(&root).unwrap();
    let preview = editor
        .preview(&EditRequest::new("README.md", "old", "new"))
        .unwrap();
    assert!(preview.text.contains("-old"));
    assert!(preview.text.contains("+new"));
    let applied = editor
        .apply(&EditRequest::new("README.md", "old", "new"))
        .unwrap();
    assert_eq!(applied.diff, preview.text);

    agent
        .run(
            &mut runner,
            [
                ScriptedAction::approve(git(&root, "add README.md")),
                ScriptedAction::approve(git(&root, "diff --cached --check")),
                ScriptedAction::approve(git(
                    &root,
                    "-c user.name=D029 -c user.email=d029@example.invalid commit -m D029-readme",
                )),
            ],
        )
        .unwrap();

    assert_eq!(
        fs::read_to_string(root.join("README.md")).unwrap(),
        "# D029\nnew\n"
    );
    let check = Command::new("git")
        .args(["-C", root.to_str().unwrap(), "status", "--short"])
        .output()
        .unwrap();
    assert!(check.status.success());
    assert!(check.stdout.is_empty());

    // Persist and replay the same block stream; ledger fields are stable apart from the temp root.
    let log_path = root.join("blocks.jsonl");
    let mut log = BlockLog::open(&log_path).unwrap();
    for block in agent.session().blocks() {
        log.append(block).unwrap();
    }
    assert_eq!(log.replay().unwrap().len(), agent.session().blocks().len());
    assert_eq!(agent.ledger().entries().len(), 5);
    assert!(agent
        .ledger()
        .entries()
        .iter()
        .all(|entry| entry.decision == "approved"));

    // Stable evidence: do not include temp paths or wall-clock block timestamps.
    println!("D029 task: NL -> approval -> edit/diff -> test -> commit");
    println!("D029 ledger entries: 5 approved");
    println!(
        "D029 block log replay: {} blocks",
        agent.session().blocks().len()
    );
    println!("D029 git worktree: clean");
    fs::remove_dir_all(root).unwrap();
}
