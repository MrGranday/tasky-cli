use std::fs;
use std::path::PathBuf;

use assert_cmd::Command;

const ESC: char = '\u{1b}';

fn fresh_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("Failed to create test directory");
    dir
}

fn tasky(dir: &PathBuf) -> Command {
    let mut command = Command::cargo_bin("tasky-cli").expect("tasky-cli binary");
    command.current_dir(dir).env_remove("NO_COLOR");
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

/// One task so `list` renders its colorized status column.
fn seed_task(dir: &PathBuf) {
    // Seed without color handling; we only care about the `list` output.
    tasky(dir)
        .args(["add", "color me"])
        .output()
        .expect("add task");
}

#[test]
fn no_color_flag_disables_ansi_escapes() {
    let dir = fresh_dir("tasky_cli_no_color_flag");
    seed_task(&dir);

    let colored = run(&dir, &["list"]);
    assert!(
        colored.contains(ESC),
        "baseline should contain ANSI escapes: {colored:?}"
    );

    let plain = run(&dir, &["list", "--no-color"]);
    assert!(!plain.contains(ESC), "no ANSI escapes expected: {plain:?}");
    assert!(plain.contains("color me"), "content must be unchanged");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn no_color_flag_works_before_and_after_subcommand() {
    let dir = fresh_dir("tasky_cli_no_color_position");
    seed_task(&dir);

    // `--no-color` is global, so clap accepts it before and after the subcommand.
    let before = run(&dir, &["--no-color", "list"]);
    let after = run(&dir, &["list", "--no-color"]);

    assert!(
        !before.contains(ESC),
        "no ANSI escapes expected: {before:?}"
    );
    assert!(!after.contains(ESC), "no ANSI escapes expected: {after:?}");
    assert_eq!(before, after);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn no_color_env_var_still_disables_color() {
    let dir = fresh_dir("tasky_cli_no_color_env");
    seed_task(&dir);

    let output = tasky(&dir)
        .args(["list"])
        .env("NO_COLOR", "1")
        .output()
        .expect("Failed to run tasky-cli");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 output");

    assert!(
        !stdout.contains(ESC),
        "no ANSI escapes expected: {stdout:?}"
    );
    assert!(stdout.contains("color me"), "content must be unchanged");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn color_enabled_false_in_config_is_honored() {
    let dir = fresh_dir("tasky_cli_no_color_config");
    seed_task(&dir);
    fs::write(
        dir.join(".tasky_config.json"),
        r#"{"color_enabled": false}"#,
    )
    .expect("write config");

    let stdout = run(&dir, &["list"]);

    assert!(
        !stdout.contains(ESC),
        "no ANSI escapes expected: {stdout:?}"
    );
    assert!(stdout.contains("color me"), "content must be unchanged");

    let _ = fs::remove_dir_all(&dir);
}
