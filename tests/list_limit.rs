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

/// Three tasks added in non-alphabetical order so sorting is observable.
fn seed_tasks(prefix: &str) -> PathBuf {
    let dir = fresh_dir(prefix);
    for text in ["banana", "apple", "cherry"] {
        tasky(&dir).args(["add", text]).assert().success();
    }
    dir
}

#[test]
fn limit_zero_shows_no_tasks() {
    let dir = seed_tasks("tasky_cli_limit_zero");

    assert_eq!(
        run_json(&dir, &["list", "--limit", "0", "--json"]),
        serde_json::json!([]),
        "--limit 0 must emit an empty JSON array"
    );

    let output = tasky(&dir)
        .args(["list", "--limit", "0"])
        .output()
        .expect("Failed to run tasky-cli");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("No tasks match your criteria."),
        "stdout: {stdout}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn limit_larger_than_task_count_returns_everything() {
    let dir = seed_tasks("tasky_cli_limit_large");

    let listed = run_json(&dir, &["list", "--limit", "99", "--json"]);
    let listed = listed.as_array().expect("task array");

    assert_eq!(listed.len(), 3, "all tasks should be returned");
    let texts: Vec<&str> = listed.iter().map(|t| t["text"].as_str().unwrap()).collect();
    assert_eq!(texts, ["banana", "apple", "cherry"]);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn limit_applies_with_json_output() {
    let dir = seed_tasks("tasky_cli_limit_json");

    let listed = run_json(&dir, &["list", "--limit", "2", "--json"]);
    let listed = listed.as_array().expect("task array");

    assert_eq!(listed.len(), 2, "JSON output must respect --limit");
    assert_eq!(listed[0]["text"], "banana");
    assert_eq!(listed[1]["text"], "apple");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn limit_applies_after_sorting() {
    let dir = seed_tasks("tasky_cli_limit_sort");

    let listed = run_json(&dir, &["list", "--sort", "text", "--limit", "2", "--json"]);
    let listed = listed.as_array().expect("task array");

    assert_eq!(listed.len(), 2);
    let texts: Vec<&str> = listed.iter().map(|t| t["text"].as_str().unwrap()).collect();
    assert_eq!(
        texts,
        ["apple", "banana"],
        "the first N tasks of the sorted list must be returned"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn limit_applies_after_filtering() {
    let dir = seed_tasks("tasky_cli_limit_filter");
    tasky(&dir).args(["done", "2"]).assert().success(); // "apple" done

    let listed = run_json(
        &dir,
        &[
            "list",
            "--pending",
            "--sort",
            "text",
            "--limit",
            "1",
            "--json",
        ],
    );
    let listed = listed.as_array().expect("task array");

    assert_eq!(listed.len(), 1);
    assert_eq!(
        listed[0]["text"], "banana",
        "filtering runs before truncation"
    );

    let _ = fs::remove_dir_all(&dir);
}
