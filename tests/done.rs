use std::fs;
use tasky_cli::{
    commands::{add_task, done_task, undone_task},
    storage::load_tasks_from_file,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_done_task_marks_done() {
        let file = "test_done.json";
        let _ = fs::remove_file(file);

        let mut tasks = vec![];
        add_task(
            &mut tasks,
            "Test task".to_string(),
            Some("2026-12-25".to_string()),
            None,
            None,
            file,
        )
        .unwrap();

        assert!(!tasks[0].done);

        let updated = done_task(&mut tasks, 1, file).unwrap();
        assert!(updated.done);

        let loaded = load_tasks_from_file(file).unwrap();
        assert!(loaded[0].done);

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_undone_task_marks_pending() {
        let file = "test_undone.json";
        let _ = fs::remove_file(file);

        let mut tasks = vec![];
        add_task(&mut tasks, "Task".to_string(), None, None, None, file).unwrap();
        done_task(&mut tasks, 1, file).unwrap();
        assert!(tasks[0].done);

        let updated = undone_task(&mut tasks, 1, file).unwrap();
        assert!(!updated.done);

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_done_task_invalid_id() {
        let file = "test_done_invalid.json";
        let _ = fs::remove_file(file);

        let mut tasks = vec![];
        add_task(&mut tasks, "Task".to_string(), None, None, None, file).unwrap();

        let result = done_task(&mut tasks, 999, file);
        assert!(result.is_err());

        let _ = fs::remove_file(file);
    }
}
