#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;

    use serde_json::{Value, json};
    use tasky_cli::{Task, commands::tasks_to_json, storage::save_tasks_to_file};

    fn sample_tasks() -> Vec<Task> {
        vec![
            Task {
                text: "Task 1".to_string(),
                done: false,
                date_string: Some("2025-08-03".to_string()),
            },
            Task {
                text: "Task \"2\"".to_string(),
                done: true,
                date_string: None,
            },
        ]
    }

    /// Runs the real binary in its own empty directory, so it reads the
    /// `tasks.json` written there and not the one in the repository.
    fn run_list_json(dir_name: &str, tasks: Option<&[Task]>) -> String {
        let dir: PathBuf = std::env::temp_dir().join(dir_name);
        let _ = fs::remove_dir_all(&dir); // Clean up before test
        fs::create_dir_all(&dir).expect("Failed to create test directory");

        if let Some(tasks) = tasks {
            let file = dir.join("tasks.json");
            save_tasks_to_file(tasks, file.to_str().expect("Non UTF-8 temp path"));
        }

        let output = Command::new(env!("CARGO_BIN_EXE_tasky-cli"))
            .args(["list", "--json"])
            .current_dir(&dir)
            .output()
            .expect("Failed to run tasky-cli");

        let _ = fs::remove_dir_all(&dir); // Clean up after test

        assert!(output.status.success(), "list --json should succeed");
        String::from_utf8(output.stdout).expect("Output should be UTF-8")
    }

    #[test]
    fn test_tasks_to_json() {
        let parsed: Value =
            serde_json::from_str(&tasks_to_json(&sample_tasks())).expect("Expected valid JSON");

        assert_eq!(
            parsed,
            json!([
                {
                    "index": 0,
                    "text": "Task 1",
                    "done": false,
                    "date_string": "2025-08-03"
                },
                {
                    "index": 1,
                    "text": "Task \"2\"",
                    "done": true,
                    "date_string": null
                }
            ])
        );
    }

    #[test]
    fn test_tasks_to_json_empty() {
        let parsed: Value = serde_json::from_str(&tasks_to_json(&[])).expect("Expected valid JSON");

        assert_eq!(parsed, json!([]), "No tasks should give an empty array");
    }

    #[test]
    fn test_list_json_command() {
        let tasks = sample_tasks();
        let stdout = run_list_json("tasky_test_list_json", Some(&tasks));

        assert!(
            !stdout.contains('\u{1b}'),
            "JSON output must not contain color codes"
        );

        let parsed: Value = serde_json::from_str(&stdout).expect("Expected valid JSON");
        let listed = parsed.as_array().expect("Expected a JSON array");
        assert_eq!(listed.len(), 2, "Expected both tasks");
        assert_eq!(listed[0]["index"], 0);
        assert_eq!(listed[0]["text"], "Task 1");
        assert_eq!(listed[0]["date_string"], "2025-08-03");
        assert_eq!(listed[1]["index"], 1);
        assert_eq!(listed[1]["done"], true);
        assert!(listed[1]["date_string"].is_null(), "Expected no due date");
    }

    #[test]
    fn test_list_json_command_without_tasks() {
        let stdout = run_list_json("tasky_test_list_json_empty", None);

        let parsed: Value = serde_json::from_str(&stdout).expect("Expected valid JSON");
        assert_eq!(parsed, json!([]), "No tasks should give an empty array");
    }
}
