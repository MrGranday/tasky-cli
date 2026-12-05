use assert_cmd::Command;
use predicates::prelude::*;

const SUBCOMMANDS: &[&str] = &[
    "add",
    "list",
    "done",
    "undone",
    "remove",
    "edit",
    "priority",
    "category",
    "due",
    "subtask-add",
    "subtask-remove",
    "search",
    "filter",
    "sort",
    "clear",
    "stats",
    "config",
    "update",
];

fn tasky() -> Command {
    let mut command = Command::cargo_bin("tasky-cli").expect("tasky-cli binary");
    command.env("NO_COLOR", "1");
    command
}

#[test]
fn version_prints_the_crate_version() {
    tasky()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("tasky-cli"))
        .stdout(predicate::str::contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn top_level_help_lists_every_subcommand() {
    let output = tasky().arg("--help").output().expect("run tasky --help");
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    let commands = stdout
        .split_once("Commands:")
        .and_then(|(_, rest)| rest.split_once("Options:"))
        .map(|(commands, _)| commands)
        .expect("help contains Commands and Options sections");

    let listed: Vec<&str> = commands
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .collect();

    for subcommand in SUBCOMMANDS {
        assert!(
            listed.contains(subcommand),
            "missing subcommand {subcommand:?} in help; listed: {listed:?}"
        );
    }
}

#[test]
fn every_subcommand_help_exits_successfully() {
    for subcommand in SUBCOMMANDS {
        tasky()
            .args([subcommand, "--help"])
            .assert()
            .success()
            .stdout(predicate::str::contains("Usage:").and(predicate::str::contains(*subcommand)));
    }
}

#[test]
fn config_action_help_exits_successfully() {
    for action in ["get", "set", "unset"] {
        tasky()
            .args(["config", action, "--help"])
            .assert()
            .success()
            .stdout(predicate::str::contains("Usage:").and(predicate::str::contains(action)));
    }
}
