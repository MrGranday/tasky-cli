use std::fs;
use tasky_cli::{
    commands::{add_task, list_tasks},
    storage::load_tasks_from_file,
    task::{Priority, TaskyError},
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_task_with_date_priority_and_category() {
        let file = "test_add_with_date.json";
        let _ = fs::remove_file(file);

        let mut tasks = vec![];
        let id = add_task(
            &mut tasks,
            "Test task".to_string(),
            Some("2026-12-25".to_string()),
            Some(Priority::High),
            Some("errands".to_string()),
            file,
        )
        .unwrap();

        assert_eq!(id, 1);
        let loaded = load_tasks_from_file(file).unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].text, "Test task");
        assert_eq!(loaded[0].priority, Priority::High);
        assert_eq!(loaded[0].category, Some("errands".to_string()));
        assert_eq!(loaded[0].date_string, Some("2026-12-25".to_string()));
        assert!(!loaded[0].done);

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_add_task_without_date() {
        let file = "test_add_without_date.json";
        let _ = fs::remove_file(file);

        let mut tasks = vec![];
        let id = add_task(&mut tasks, "No date".to_string(), None, None, None, file).unwrap();
        assert_eq!(id, 1);

        let loaded = load_tasks_from_file(file).unwrap();
        assert_eq!(loaded.len(), 1);
        assert!(loaded[0].date_string.is_none());
        assert_eq!(loaded[0].priority, Priority::default());

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_add_task_rejects_empty_text() {
        let file = "test_add_empty.json";
        let _ = fs::remove_file(file);

        let mut tasks = vec![];
        let result = add_task(&mut tasks, "   ".to_string(), None, None, None, file);
        assert!(result.is_err());
        matches!(result.unwrap_err(), TaskyError::EmptyTaskText);
        assert!(tasks.is_empty());

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_add_task_increments_ids() {
        let file = "test_add_ids.json";
        let _ = fs::remove_file(file);

        let mut tasks = vec![];
        add_task(&mut tasks, "First".to_string(), None, None, None, file).unwrap();
        add_task(&mut tasks, "Second".to_string(), None, None, None, file).unwrap();
        add_task(&mut tasks, "Third".to_string(), None, None, None, file).unwrap();

        assert_eq!(tasks[0].id, 1);
        assert_eq!(tasks[1].id, 2);
        assert_eq!(tasks[2].id, 3);

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_list_does_not_modify() {
        let file = "test_list.json";
        let _ = fs::remove_file(file);

        let mut tasks = vec![];
        add_task(&mut tasks, "A".to_string(), None, None, None, file).unwrap();
        add_task(&mut tasks, "B".to_string(), None, None, None, file).unwrap();

        let before = load_tasks_from_file(file).unwrap();
        list_tasks(&before, None, None, None, false, None, false, None, false).unwrap();
        let after = load_tasks_from_file(file).unwrap();

        assert_eq!(before.len(), after.len());
        assert_eq!(before[0].text, after[0].text);

        let _ = fs::remove_file(file);
    }
}
