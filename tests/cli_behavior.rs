use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use serde_json::Value;

fn fresh_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("Failed to create test directory");
    dir
}

fn run(dir: &PathBuf, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_tasky-cli"))
        .args(args)
        .current_dir(dir)
        .env("NO_COLOR", "1")
        .output()
        .expect("Failed to run tasky-cli")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).to_string()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).to_string()
}

#[test]
fn missing_task_error_is_friendly() {
    let dir = fresh_dir("tasky_cli_missing_task");
    let output = run(&dir, &["done", "999"]);
    assert_eq!(output.status.code(), Some(1));
    let err = stderr(&output);
    assert!(err.contains("task with id 999 not found"), "stderr: {err}");
    assert!(!err.contains("TaskNotFound"), "debug output leaked: {err}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn invalid_date_is_rejected() {
    let dir = fresh_dir("tasky_cli_bad_date");
    let output = run(&dir, &["add", "Task", "-d", "not-a-date"]);
    assert_eq!(output.status.code(), Some(1));
    let err = stderr(&output);
    assert!(err.contains("invalid date 'not-a-date'"), "stderr: {err}");
    assert!(!dir.join("tasks.json").exists(), "nothing should be saved");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn invalid_sort_criterion_is_rejected() {
    let dir = fresh_dir("tasky_cli_bad_sort");
    let output = run(&dir, &["sort", "banana"]);
    assert_eq!(output.status.code(), Some(1));
    let err = stderr(&output);
    assert!(
        err.contains("invalid sort criterion 'banana'"),
        "stderr: {err}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn empty_list_shows_onboarding_message() {
    let dir = fresh_dir("tasky_cli_empty_list");
    let output = run(&dir, &["list"]);
    assert!(output.status.success());
    assert!(
        stdout(&output).contains("No tasks yet"),
        "stdout: {}",
        stdout(&output)
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn stats_json_is_valid_json() {
    let dir = fresh_dir("tasky_cli_stats_json");
    assert!(run(&dir, &["add", "one"]).status.success());
    let output = run(&dir, &["stats", "--json"]);
    assert!(output.status.success());
    let parsed: Value = serde_json::from_str(&stdout(&output)).expect("valid JSON");
    assert_eq!(parsed["total"], 1);
    assert_eq!(parsed["pending"], 1);
    assert_eq!(parsed["done"], 0);
    assert_eq!(parsed["by_priority"]["medium"], 1);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn configured_default_priority_is_applied() {
    let dir = fresh_dir("tasky_cli_default_priority");
    assert!(
        run(&dir, &["config", "set", "default_priority", "high"])
            .status
            .success()
    );
    assert!(run(&dir, &["add", "implicit high"]).status.success());
    let output = run(&dir, &["list", "--json"]);
    let parsed: Value = serde_json::from_str(&stdout(&output)).expect("valid JSON");
    assert_eq!(parsed[0]["priority"], "High");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn subtask_remove_uses_one_based_positions() {
    let dir = fresh_dir("tasky_cli_subtask_one_based");
    assert!(run(&dir, &["add", "parent"]).status.success());
    assert!(run(&dir, &["subtask-add", "1", "first"]).status.success());
    assert!(run(&dir, &["subtask-add", "1", "second"]).status.success());
    assert!(run(&dir, &["subtask-remove", "1", "1"]).status.success());

    let output = run(&dir, &["list", "--json"]);
    let parsed: Value = serde_json::from_str(&stdout(&output)).expect("valid JSON");
    assert_eq!(parsed[0]["subtasks"], serde_json::json!(["second"]));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn duplicate_subtask_is_rejected() {
    let dir = fresh_dir("tasky_cli_dup_subtask");
    assert!(run(&dir, &["add", "parent"]).status.success());
    assert!(run(&dir, &["subtask-add", "1", "step"]).status.success());
    let output = run(&dir, &["subtask-add", "1", "  step "]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("already exists"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn added_text_is_trimmed_and_sanitized() {
    let dir = fresh_dir("tasky_cli_trim");
    let raw = "  padded \u{1b}[31mred  ";
    assert!(run(&dir, &["add", raw]).status.success());
    let output = run(&dir, &["list", "--json"]);
    let parsed: Value = serde_json::from_str(&stdout(&output)).expect("valid JSON");
    assert_eq!(parsed[0]["text"], "padded [31mred");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn search_matches_category_and_subtasks() {
    let dir = fresh_dir("tasky_cli_search_scope");
    assert!(
        run(&dir, &["add", "plain", "-c", "errands"])
            .status
            .success()
    );
    assert!(run(&dir, &["add", "parent"]).status.success());
    assert!(
        run(&dir, &["subtask-add", "2", "buy milk"])
            .status
            .success()
    );

    let by_category = run(&dir, &["search", "errands", "--json"]);
    let parsed: Value = serde_json::from_str(&stdout(&by_category)).expect("valid JSON");
    assert_eq!(parsed.as_array().unwrap().len(), 1);
    assert_eq!(parsed[0]["text"], "plain");

    let by_subtask = run(&dir, &["search", "milk", "--json"]);
    let parsed: Value = serde_json::from_str(&stdout(&by_subtask)).expect("valid JSON");
    assert_eq!(parsed.as_array().unwrap().len(), 1);
    assert_eq!(parsed[0]["text"], "parent");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn corrupt_tasks_file_gives_guidance() {
    let dir = fresh_dir("tasky_cli_corrupt");
    fs::write(dir.join("tasks.json"), "{ not valid json").unwrap();
    let output = run(&dir, &["list"]);
    assert_eq!(output.status.code(), Some(1));
    let err = stderr(&output);
    assert!(err.contains("could not read task data"), "stderr: {err}");
    assert!(err.contains("hint:"), "stderr: {err}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn config_unset_restores_default() {
    let dir = fresh_dir("tasky_cli_config_unset");
    assert!(
        run(&dir, &["config", "set", "default_priority", "high"])
            .status
            .success()
    );
    assert!(
        run(&dir, &["config", "unset", "default_priority"])
            .status
            .success()
    );
    assert!(run(&dir, &["add", "plain"]).status.success());
    let output = run(&dir, &["list", "--json"]);
    let parsed: Value = serde_json::from_str(&stdout(&output)).expect("valid JSON");
    assert_eq!(parsed[0]["priority"], "Medium");
    let _ = fs::remove_dir_all(&dir);
}
