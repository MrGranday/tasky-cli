use std::fs;
use tasky_cli::{
    commands::{add_task, edit_due_date, edit_priority, edit_task},
    task::Priority,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_edit_task_success() {
        let file = "test_edit_success.json";
        let _ = fs::remove_file(file);

        let mut tasks = vec![];
        add_task(&mut tasks, "Original".to_string(), None, None, None, file).unwrap();

        let edited = edit_task(&mut tasks, 1, "Updated".to_string(), file).unwrap();
        assert_eq!(edited.text, "Updated");
        assert_eq!(tasks[0].text, "Updated");

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_edit_task_rejects_empty_text() {
        let file = "test_edit_empty.json";
        let _ = fs::remove_file(file);

        let mut tasks = vec![];
        add_task(&mut tasks, "Original".to_string(), None, None, None, file).unwrap();

        let result = edit_task(&mut tasks, 1, "   ".to_string(), file);
        assert!(result.is_err());

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_edit_task_invalid_id() {
        let file = "test_edit_invalid.json";
        let _ = fs::remove_file(file);

        let mut tasks = vec![];
        add_task(&mut tasks, "Original".to_string(), None, None, None, file).unwrap();

        let result = edit_task(&mut tasks, 99, "X".to_string(), file);
        assert!(result.is_err());

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_edit_priority() {
        let file = "test_edit_priority.json";
        let _ = fs::remove_file(file);

        let mut tasks = vec![];
        add_task(&mut tasks, "Task".to_string(), None, None, None, file).unwrap();

        edit_priority(&mut tasks, 1, Priority::Critical, file).unwrap();
        assert_eq!(tasks[0].priority, Priority::Critical);

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_edit_due_date_validates() {
        let file = "test_edit_date.json";
        let _ = fs::remove_file(file);

        let mut tasks = vec![];
        add_task(&mut tasks, "Task".to_string(), None, None, None, file).unwrap();

        assert!(edit_due_date(&mut tasks, 1, Some("bad".to_string()), file).is_err());
        edit_due_date(&mut tasks, 1, Some("2027-01-01".to_string()), file).unwrap();
        assert_eq!(tasks[0].date_string, Some("2027-01-01".to_string()));

        let _ = fs::remove_file(file);
    }
}
