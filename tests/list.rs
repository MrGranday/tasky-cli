use tasky_cli::{
    commands::{
        add_subtask, done_task, edit_category, filter_tasks, list_tasks, remove_subtask,
        search_tasks, sort_tasks,
    },
    task::Priority,
};

fn build_tasks() -> Vec<tasky_cli::task::Task> {
    vec![
        tasky_cli::task::Task {
            id: 1,
            text: "Buy milk".to_string(),
            done: false,
            priority: Priority::High,
            category: Some("errands".to_string()),
            date_string: Some("2026-12-31".to_string()),
            subtasks: vec!["go to store".to_string()],
            created_at: "2026-12-01 10:00:00".to_string(),
            updated_at: None,
        },
        tasky_cli::task::Task {
            id: 2,
            text: "Write code".to_string(),
            done: true,
            priority: Priority::Medium,
            category: Some("work".to_string()),
            date_string: Some("2026-12-01".to_string()),
            subtasks: Vec::new(),
            created_at: "2026-12-01 09:00:00".to_string(),
            updated_at: None,
        },
        tasky_cli::task::Task {
            id: 3,
            text: "Read book".to_string(),
            done: false,
            priority: Priority::Low,
            category: None,
            date_string: None,
            subtasks: Vec::new(),
            created_at: "2026-12-01 08:00:00".to_string(),
            updated_at: None,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_all_returns_all() {
        let tasks = build_tasks();
        // Should not panic and returns Ok.
        list_tasks(&tasks, None, None, None, false, None, false, None, false).unwrap();
    }

    #[test]
    fn test_list_json_output() {
        let tasks = build_tasks();
        list_tasks(&tasks, None, None, None, false, None, true, None, false).unwrap();
    }

    #[test]
    fn test_filter_by_done() {
        let tasks = build_tasks();
        let pending: Vec<&tasky_cli::task::Task> = tasks.iter().filter(|t| !t.done).collect();
        assert_eq!(pending.len(), 2);
    }

    #[test]
    fn test_filter_by_priority() {
        let tasks = build_tasks();
        let high: Vec<&tasky_cli::task::Task> = tasks
            .iter()
            .filter(|t| t.priority == Priority::High)
            .collect();
        assert_eq!(high.len(), 1);
    }

    #[test]
    fn test_filter_tasks_function() {
        let tasks = build_tasks();
        filter_tasks(&tasks, Some(false), None, None, false, false).unwrap();
        filter_tasks(&tasks, Some(true), None, None, false, false).unwrap();
        filter_tasks(&tasks, None, Some(Priority::High), None, false, false).unwrap();
    }

    #[test]
    fn test_sort_tasks_function() {
        let tasks = build_tasks();
        sort_tasks(&tasks, "id", false).unwrap();
        sort_tasks(&tasks, "text", false).unwrap();
        sort_tasks(&tasks, "priority", false).unwrap();
        sort_tasks(&tasks, "done", false).unwrap();
    }

    #[test]
    fn test_search_tasks_function() {
        let tasks = build_tasks();
        search_tasks(&tasks, "milk", false).unwrap();
        search_tasks(&tasks, "nomatch", false).unwrap();
        search_tasks(&tasks, "milk", true).unwrap();
    }

    #[test]
    fn test_add_and_remove_subtask() {
        let mut tasks = build_tasks();
        let _ = add_subtask(&mut tasks, 3, "chapter 1".to_string(), "subtest.json");
        assert_eq!(tasks.iter().find(|t| t.id == 3).unwrap().subtasks.len(), 1);

        let _ = remove_subtask(&mut tasks, 3, 1, "subtest.json");
        assert_eq!(tasks.iter().find(|t| t.id == 3).unwrap().subtasks.len(), 0);

        let _ = std::fs::remove_file("subtest.json");
    }

    #[test]
    fn test_edit_category() {
        let mut tasks = build_tasks();
        let _ = edit_category(&mut tasks, 3, Some("study".to_string()), "cat.json");
        assert_eq!(
            tasks.iter().find(|t| t.id == 3).unwrap().category,
            Some("study".to_string())
        );

        let _ = edit_category(&mut tasks, 3, None, "cat.json");
        assert_eq!(tasks.iter().find(|t| t.id == 3).unwrap().category, None);

        let _ = std::fs::remove_file("cat.json");
    }

    #[test]
    fn test_done_task_in_list() {
        let mut tasks = build_tasks();
        let _ = done_task(&mut tasks, 1, "done.json");
        assert!(tasks.iter().find(|t| t.id == 1).unwrap().done);

        let _ = std::fs::remove_file("done.json");
    }
}
