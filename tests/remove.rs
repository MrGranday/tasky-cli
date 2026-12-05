use std::fs;
use tasky_cli::{
    commands::{add_task, clear_tasks, remove_task},
    storage::load_tasks_from_file,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_remove_task_by_id() {
        let file = "test_remove.json";
        let _ = fs::remove_file(file);

        let mut tasks = vec![];
        add_task(&mut tasks, "Task 1".to_string(), None, None, None, file).unwrap();
        add_task(&mut tasks, "Task 2".to_string(), None, None, None, file).unwrap();

        let loaded = load_tasks_from_file(file).unwrap();
        assert_eq!(loaded.len(), 2);

        let removed = remove_task(&mut tasks, 1, file).unwrap();
        assert_eq!(removed.text, "Task 1");

        let loaded = load_tasks_from_file(file).unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].text, "Task 2");

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_remove_task_invalid_id() {
        let file = "test_remove_invalid.json";
        let _ = fs::remove_file(file);

        let mut tasks = vec![];
        add_task(&mut tasks, "Task 1".to_string(), None, None, None, file).unwrap();

        let result = remove_task(&mut tasks, 99, file);
        assert!(result.is_err());

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_clear_all_tasks() {
        let file = "test_clear_all.json";
        let _ = fs::remove_file(file);

        let mut tasks = vec![];
        add_task(&mut tasks, "A".to_string(), None, None, None, file).unwrap();
        add_task(&mut tasks, "B".to_string(), None, None, None, file).unwrap();

        let removed = clear_tasks(&mut tasks, false, file).unwrap();
        assert_eq!(removed, 2);
        assert!(tasks.is_empty());

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_clear_done_only() {
        let file = "test_clear_done.json";
        let _ = fs::remove_file(file);

        let mut tasks = vec![];
        add_task(&mut tasks, "Pending".to_string(), None, None, None, file).unwrap();
        add_task(&mut tasks, "Done".to_string(), None, None, None, file).unwrap();
        tasky_cli::commands::done_task(&mut tasks, 2, file).unwrap();

        let removed = clear_tasks(&mut tasks, true, file).unwrap();
        assert_eq!(removed, 1);
        assert_eq!(tasks.len(), 1);
        assert!(!tasks[0].done);

        let _ = fs::remove_file(file);
    }
}
