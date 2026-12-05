use std::fs;
use std::path::PathBuf;

use assert_cmd::Command;
use serde_json::Value;

fn fresh_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("Failed to create test directory");
    dir
}

fn tasky(dir: &PathBuf) -> Command {
    let mut command = Command::cargo_bin("tasky-cli").expect("tasky-cli binary");
    command.current_dir(dir).env("NO_COLOR", "1");
    command
}

fn add(dir: &PathBuf, text: &str) {
    tasky(dir).args(["add", text]).assert().success();
}

fn run_json(dir: &PathBuf, args: &[&str]) -> Value {
    let output = tasky(dir)
        .args(args)
        .output()
        .expect("Failed to run tasky-cli");
    assert!(
        output.status.success(),
        "tasky {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("valid JSON")
}

/// Run the same setup in two directories so an alias can be compared with its
/// canonical command without sharing mutable state.
fn seed_pair(prefix: &str) -> (PathBuf, PathBuf) {
    let alias = fresh_dir(&format!("{prefix}_alias"));
    let canonical = fresh_dir(&format!("{prefix}_canonical"));
    for dir in [&alias, &canonical] {
        add(dir, "first");
        add(dir, "second");
        add(dir, "third");
    }
    (alias, canonical)
}

fn tasks_without_timestamps(dir: &PathBuf) -> Value {
    let mut tasks = run_json(dir, &["list", "--json"]);
    for task in tasks.as_array_mut().expect("task array") {
        let task = task.as_object_mut().expect("task object");
        task.remove("created_at");
        task.remove("updated_at");
    }
    tasks
}

#[test]
fn ls_behaves_like_list() {
    let dir = fresh_dir("tasky_cli_alias_ls");
    add(&dir, "one");
    add(&dir, "two");
    tasky(&dir).args(["done", "2"]).assert().success();

    assert_eq!(
        run_json(&dir, &["ls", "--json"]),
        run_json(&dir, &["list", "--json"])
    );
    assert_eq!(
        run_json(&dir, &["ls", "--pending", "--json"]),
        run_json(&dir, &["list", "--pending", "--json"])
    );
    assert_eq!(
        run_json(&dir, &["ls", "--done", "--json"]),
        run_json(&dir, &["list", "--done", "--json"])
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn do_behaves_like_done() {
    let (alias, canonical) = seed_pair("tasky_cli_alias_do");

    tasky(&alias).args(["do", "2"]).assert().success();
    tasky(&canonical).args(["done", "2"]).assert().success();

    assert_eq!(
        tasks_without_timestamps(&alias),
        tasks_without_timestamps(&canonical)
    );

    let _ = fs::remove_dir_all(&alias);
    let _ = fs::remove_dir_all(&canonical);
}

#[test]
fn undo_behaves_like_undone() {
    let (alias, canonical) = seed_pair("tasky_cli_alias_undo");
    for dir in [&alias, &canonical] {
        tasky(dir).args(["done", "1"]).assert().success();
    }

    tasky(&alias).args(["undo", "1"]).assert().success();
    tasky(&canonical).args(["undone", "1"]).assert().success();

    assert_eq!(
        tasks_without_timestamps(&alias),
        tasks_without_timestamps(&canonical)
    );

    let _ = fs::remove_dir_all(&alias);
    let _ = fs::remove_dir_all(&canonical);
}

#[test]
fn rm_behaves_like_remove() {
    let (alias, canonical) = seed_pair("tasky_cli_alias_rm");

    tasky(&alias).args(["rm", "2"]).assert().success();
    tasky(&canonical).args(["remove", "2"]).assert().success();

    assert_eq!(
        tasks_without_timestamps(&alias),
        tasks_without_timestamps(&canonical)
    );

    let _ = fs::remove_dir_all(&alias);
    let _ = fs::remove_dir_all(&canonical);
}

#[test]
fn aliases_appear_in_help() {
    let dir = fresh_dir("tasky_cli_alias_help");
    let output = tasky(&dir)
        .arg("--help")
        .output()
        .expect("run tasky --help");
    assert!(output.status.success());

    let help = String::from_utf8_lossy(&output.stdout);
    let commands = help
        .split_once("Commands:")
        .and_then(|(_, rest)| rest.split_once("Options:"))
        .map(|(commands, _)| commands)
        .expect("help contains Commands and Options sections");

    for alias in ["ls", "rm", "do", "undo"] {
        assert!(
            commands.contains(&format!("[aliases: {alias}]")),
            "alias {alias:?} missing from help; Commands section: {commands}"
        );
    }

    let _ = fs::remove_dir_all(&dir);
}
