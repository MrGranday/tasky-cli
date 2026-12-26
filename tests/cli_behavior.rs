use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use serde_json::Value;
use tasky_cli::MAX_TEXT_LEN;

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

#[test]
fn config_get_uses_defaults_when_file_is_missing() {
    let dir = fresh_dir("tasky_cli_config_defaults");
    let config_file = dir.join(".tasky_config.json");

    assert!(!config_file.exists());
    let output = run(&dir, &["config", "get"]);
    assert!(output.status.success(), "stderr: {}", stderr(&output));

    let parsed: Value = serde_json::from_str(&stdout(&output)).expect("valid JSON");
    assert_eq!(
        parsed,
        serde_json::json!({
            "default_priority": null,
            "default_category": null,
            "color_enabled": null,
            "date_format": null
        })
    );
    assert!(
        !config_file.exists(),
        "reading defaults must not create a file"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn config_set_accepts_and_persists_valid_values_for_each_key() {
    let dir = fresh_dir("tasky_cli_config_valid_values");
    let config_file = dir.join(".tasky_config.json");

    for priority in ["low", "medium", "high", "critical"] {
        let output = run(&dir, &["config", "set", "default_priority", priority]);
        assert!(
            output.status.success(),
            "priority {priority:?}: {}",
            stderr(&output)
        );
        let parsed: Value =
            serde_json::from_slice(&fs::read(&config_file).expect("config file exists"))
                .expect("valid config JSON");
        assert_eq!(parsed["default_priority"], priority);
    }

    let output = run(&dir, &["config", "set", "default_category", "  errands  "]);
    assert!(output.status.success(), "stderr: {}", stderr(&output));
    let parsed: Value = serde_json::from_slice(&fs::read(&config_file).unwrap()).unwrap();
    assert_eq!(parsed["default_category"], "errands");

    let max_category = "x".repeat(MAX_TEXT_LEN);
    let output = run(&dir, &["config", "set", "default_category", &max_category]);
    assert!(output.status.success(), "stderr: {}", stderr(&output));
    let parsed: Value = serde_json::from_slice(&fs::read(&config_file).unwrap()).unwrap();
    assert_eq!(
        parsed["default_category"].as_str().unwrap().chars().count(),
        MAX_TEXT_LEN
    );

    for enabled in ["true", "false"] {
        let output = run(&dir, &["config", "set", "color_enabled", enabled]);
        assert!(
            output.status.success(),
            "color_enabled {enabled:?}: {}",
            stderr(&output)
        );
        let parsed: Value = serde_json::from_slice(&fs::read(&config_file).unwrap()).unwrap();
        assert_eq!(parsed["color_enabled"], enabled == "true");
    }

    let output = run(&dir, &["config", "set", "date_format", "%Y-%m-%d"]);
    assert!(output.status.success(), "stderr: {}", stderr(&output));
    let parsed: Value = serde_json::from_slice(&fs::read(&config_file).unwrap()).unwrap();
    assert_eq!(parsed["date_format"], "%Y-%m-%d");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn config_set_rejects_invalid_values_and_unknown_keys() {
    let dir = fresh_dir("tasky_cli_config_invalid_values");
    let config_file = dir.join(".tasky_config.json");
    let too_long_category = "x".repeat(MAX_TEXT_LEN + 1);
    let invalid_values = [
        ("default_priority", "urgent", "invalid priority"),
        ("default_category", too_long_category.as_str(), "4096"),
        ("color_enabled", "maybe", "invalid bool"),
        ("date_format", "   ", "date_format must not be empty"),
    ];

    for (key, value, expected_error) in invalid_values {
        let output = run(&dir, &["config", "set", key, value]);
        assert!(!output.status.success(), "{key} accepted {value:?}");
        assert!(
            stderr(&output).contains(expected_error),
            "{key} error did not contain {expected_error:?}: {}",
            stderr(&output)
        );
        assert!(
            !config_file.exists(),
            "invalid values must not be persisted"
        );
    }

    let output = run(&dir, &["config", "set", "unknown_key", "value"]);
    assert!(!output.status.success());
    assert_eq!(
        stderr(&output).trim(),
        "error: config parse error: unknown config key: unknown_key"
    );
    assert!(!config_file.exists(), "unknown keys must not be persisted");

    let _ = fs::remove_dir_all(&dir);
}
