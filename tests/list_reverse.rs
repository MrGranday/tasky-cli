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

fn run(dir: &PathBuf, args: &[&str]) -> String {
    let output = tasky(dir)
        .args(args)
        .output()
        .expect("Failed to run tasky-cli");
    assert!(
        output.status.success(),
        "tasky {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("UTF-8 output")
}

fn run_json(dir: &PathBuf, args: &[&str]) -> Value {
    serde_json::from_str(&run(dir, args)).expect("valid JSON")
}

/// Three tasks added in non-alphabetical order so both sorting and reversing are observable.
fn seed_tasks(prefix: &str) -> PathBuf {
    let dir = fresh_dir(prefix);
    for text in ["banana", "apple", "cherry"] {
        tasky(&dir).args(["add", text]).assert().success();
    }
    dir
}

fn texts(listed: &Value) -> Vec<&str> {
    listed
        .as_array()
        .expect("task array")
        .iter()
        .map(|t| t["text"].as_str().unwrap())
        .collect()
}

#[test]
fn reverse_alone_reverses_display_order() {
    let dir = seed_tasks("tasky_cli_reverse_alone");

    let forward = run(&dir, &["list"]);
    let backward = run(&dir, &["list", "--reverse"]);

    let position = |out: &str, needle: &str| out.find(needle).expect("task in output");
    // Default order is by id: banana(1), apple(2), cherry(3).
    assert!(position(&forward, "banana") < position(&forward, "cherry"));
    assert!(position(&backward, "cherry") < position(&backward, "apple"));
    assert!(position(&backward, "apple") < position(&backward, "banana"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn reverse_applies_after_sorting() {
    let dir = seed_tasks("tasky_cli_reverse_sort");

    let sorted = run_json(&dir, &["list", "--sort", "text", "--json"]);
    assert_eq!(texts(&sorted), ["apple", "banana", "cherry"]);

    let sorted_reversed = run_json(&dir, &["list", "--sort", "text", "--reverse", "--json"]);
    assert_eq!(
        texts(&sorted_reversed),
        ["cherry", "banana", "apple"],
        "reversal must happen after sorting"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn reverse_with_json_emits_reversed_json() {
    let dir = seed_tasks("tasky_cli_reverse_json");

    let listed = run_json(&dir, &["list", "--reverse", "--json"]);
    let ids: Vec<u64> = listed
        .as_array()
        .expect("task array")
        .iter()
        .map(|t| t["id"].as_u64().unwrap())
        .collect();

    assert_eq!(ids, [3, 2, 1], "JSON output must be reversed and valid");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn limit_applies_before_reverse() {
    let dir = seed_tasks("tasky_cli_reverse_limit");

    // Default order is by id: banana(1), apple(2), cherry(3). --limit selects
    // the first N after filtering/sorting; --reverse then only reorders the
    // selected tasks for display.
    let listed = run_json(&dir, &["list", "--limit", "2", "--reverse", "--json"]);
    assert_eq!(
        texts(&listed),
        ["apple", "banana"],
        "--limit must select before --reverse reorders"
    );

    let _ = fs::remove_dir_all(&dir);
}
