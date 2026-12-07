use std::{fs, process::Command};

use tasky_cli::{Task, storage::save_tasks_to_file};

#[test]
fn list_preserves_graphemes_and_aligns_unicode_categories() {
    let dir = std::env::temp_dir().join(format!("tasky-list-unicode-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut wide = Task::new("漢".repeat(31), None);
    wide.id = 1;
    wide.category = Some("作業".into());
    wide.subtasks = vec![format!("{}e\u{301}xyzz", "a".repeat(52))];

    let mut emoji = Task::new(format!("{}👩‍💻xyzz", "b".repeat(55)), None);
    emoji.id = 2;
    emoji.category = Some("home".into());

    save_tasks_to_file(&[wide, emoji], dir.join("tasks.json").to_str().unwrap()).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_tasky-cli"))
        .arg("list")
        .env("NO_COLOR", "1")
        .current_dir(&dir)
        .output();
    fs::remove_dir_all(dir).unwrap();
    let output = result.unwrap();
    assert!(output.status.success());
    let listed = String::from_utf8(output.stdout).unwrap();

    assert!(
        listed.contains(&format!("作業       -            {}...", "漢".repeat(28))),
        "{listed}"
    );
    assert!(
        listed.contains(&format!("home       -            {}👩‍💻...", "b".repeat(55))),
        "{listed}"
    );
    assert!(
        listed.contains(&format!("- 1. {}e\u{301}...", "a".repeat(52))),
        "{listed}"
    );
}
