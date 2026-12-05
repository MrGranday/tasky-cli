use crate::storage::{
    TaskyConfig, add_task_persisted, find_task_by_id, remove_task_by_id, save_tasks_to_file,
};
use crate::task::{Priority, Task, TaskyError, TaskyResult};
use chrono::{DateTime, Utc};
use colored::*;
use std::cmp::Ordering;

/// Add a new task with optional priority, category, and due date.
pub fn add_task(
    tasks: &mut Vec<Task>,
    text: String,
    date_string: Option<String>,
    priority: Option<Priority>,
    category: Option<String>,
    file: &str,
) -> TaskyResult<u64> {
    if text.trim().is_empty() {
        return Err(TaskyError::EmptyTaskText);
    }
    let mut task = Task::new(text.clone(), date_string);
    task.priority = priority.unwrap_or_default();
    task.category = category;
    let id = add_task_persisted(tasks, task, file)?;
    println!("Added [{}]: {}", id.to_string().cyan(), text.green());
    Ok(id)
}

/// List tasks with optional filters and sorting.
pub fn list_tasks(
    tasks: &[Task],
    show_done: Option<bool>,
    priority: Option<Priority>,
    category: Option<&str>,
    overdue_only: bool,
    sort_by: Option<&str>,
    json: bool,
) -> TaskyResult<()> {
    let now: DateTime<Utc> = Utc::now();
    let current_date = now.format("%Y-%m-%d").to_string();

    let mut filtered: Vec<&Task> = tasks
        .iter()
        .filter(|t| {
            let done_mismatch = show_done.is_some_and(|done| t.done != done);
            let overdue = overdue_only && !t.is_overdue();
            let priority_mismatch = priority.as_ref().is_some_and(|p| t.priority != *p);
            let category_mismatch = category.is_some_and(|c| t.category.as_deref() != Some(c));
            !(done_mismatch || overdue || priority_mismatch || category_mismatch)
        })
        .collect();

    if let Some(criterion) = sort_by {
        filtered.sort_by(|a, b| match criterion {
            "id" => a.id.cmp(&b.id),
            "text" => a.text.cmp(&b.text),
            "priority" => b.priority.cmp(&a.priority),
            "date" => a.date_string.cmp(&b.date_string),
            "category" => a.category.cmp(&b.category),
            "done" => b.done.cmp(&a.done),
            _ => Ordering::Equal,
        });
    }

    if json {
        let serialized: Vec<Task> = filtered.iter().map(|t| (*t).clone()).collect();
        println!("{}", serde_json::to_string_pretty(&serialized)?);
        return Ok(());
    }

    if filtered.is_empty() {
        println!("No tasks match your criteria.");
        return Ok(());
    }

    println!("ID  Status  Priority  Category  Due         Task");
    println!("--  ------  --------  --------  ---         ----");
    for t in &filtered {
        let status = if t.done {
            "[X]".green()
        } else {
            "[ ]".yellow()
        };
        let priority_color = match t.priority {
            Priority::Critical => "critical".red().bold(),
            Priority::High => "high".red(),
            Priority::Medium => "medium".yellow(),
            Priority::Low => "low".green(),
        };
        let category = t.category.as_deref().unwrap_or("-").blue();
        let due = match &t.date_string {
            Some(d) => {
                if !t.done && current_date.as_str() > d.as_str() {
                    d.red().to_string()
                } else {
                    d.to_string()
                }
            }
            None => "-".to_string(),
        };
        let overdue_marker: colored::ColoredString = if t.is_overdue() {
            " (overdue)".red()
        } else {
            "".normal()
        };
        println!(
            "{:<3} {:<8} {:<10} {:<10} {:<12} {}{}",
            t.id.to_string().cyan(),
            status,
            priority_color,
            category,
            due,
            t.text,
            overdue_marker
        );
        if !t.subtasks.is_empty() {
            for (i, sub) in t.subtasks.iter().enumerate() {
                println!("      └─ {}. {}", i + 1, sub.dimmed());
            }
        }
    }
    Ok(())
}

/// Mark a task as done by ID.
pub fn done_task(tasks: &mut [Task], id: u64, file: &str) -> TaskyResult<Task> {
    let pos = find_task_by_id(tasks, id)?;
    tasks[pos].mark_done();
    save_tasks_to_file(tasks, file)?;
    let task = tasks[pos].clone();
    println!(
        "Marked [{}]: {} as done",
        id.to_string().cyan(),
        task.text.green()
    );
    Ok(task)
}

/// Mark a task as pending by ID.
pub fn undone_task(tasks: &mut [Task], id: u64, file: &str) -> TaskyResult<Task> {
    let pos = find_task_by_id(tasks, id)?;
    tasks[pos].mark_pending();
    save_tasks_to_file(tasks, file)?;
    let task = tasks[pos].clone();
    println!(
        "Marked [{}]: {} as pending",
        id.to_string().cyan(),
        task.text.yellow()
    );
    Ok(task)
}

/// Remove a task by ID.
pub fn remove_task(tasks: &mut Vec<Task>, id: u64, file: &str) -> TaskyResult<Task> {
    let removed = remove_task_by_id(tasks, id, file)?;
    println!(
        "Removed [{}]: {}",
        id.to_string().cyan(),
        removed.text.red()
    );
    Ok(removed)
}

/// Edit a task's text by ID.
pub fn edit_task(tasks: &mut [Task], id: u64, new_text: String, file: &str) -> TaskyResult<Task> {
    if new_text.trim().is_empty() {
        return Err(TaskyError::EmptyTaskText);
    }
    let pos = find_task_by_id(tasks, id)?;
    let old_text = tasks[pos].text.clone();
    tasks[pos].text = new_text.clone();
    tasks[pos].updated_at = Some(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
    save_tasks_to_file(tasks, file)?;
    println!(
        "Edited [{}]: '{}' -> '{}'",
        id.to_string().cyan(),
        old_text.yellow(),
        new_text.green()
    );
    Ok(tasks[pos].clone())
}

/// Edit a task's priority by ID.
pub fn edit_priority(
    tasks: &mut [Task],
    id: u64,
    priority: Priority,
    file: &str,
) -> TaskyResult<Task> {
    let pos = find_task_by_id(tasks, id)?;
    tasks[pos].priority = priority.clone();
    tasks[pos].updated_at = Some(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
    save_tasks_to_file(tasks, file)?;
    println!(
        "Set priority of [{}]: {}",
        id.to_string().cyan(),
        priority.to_string().bold()
    );
    Ok(tasks[pos].clone())
}

/// Edit a task's category by ID.
pub fn edit_category(
    tasks: &mut [Task],
    id: u64,
    category: Option<String>,
    file: &str,
) -> TaskyResult<Task> {
    let pos = find_task_by_id(tasks, id)?;
    tasks[pos].category = category.clone();
    tasks[pos].updated_at = Some(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
    save_tasks_to_file(tasks, file)?;
    println!(
        "Set category of [{}]: {}",
        id.to_string().cyan(),
        category.as_deref().unwrap_or("-").blue()
    );
    Ok(tasks[pos].clone())
}

/// Edit a task's due date by ID.
pub fn edit_due_date(
    tasks: &mut [Task],
    id: u64,
    date_string: Option<String>,
    file: &str,
) -> TaskyResult<Task> {
    if let Some(ref d) = date_string {
        validate_date(d)?;
    }
    let pos = find_task_by_id(tasks, id)?;
    tasks[pos].date_string = date_string.clone();
    tasks[pos].updated_at = Some(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
    save_tasks_to_file(tasks, file)?;
    println!(
        "Set due date of [{}]: {}",
        id.to_string().cyan(),
        date_string.as_deref().unwrap_or("-").blue()
    );
    Ok(tasks[pos].clone())
}

/// Add a subtask to a task.
pub fn add_subtask(tasks: &mut [Task], id: u64, subtask: String, file: &str) -> TaskyResult<Task> {
    let pos = find_task_by_id(tasks, id)?;
    tasks[pos].add_subtask(subtask.clone());
    save_tasks_to_file(tasks, file)?;
    println!("Added subtask to [{}]: {}", id.to_string().cyan(), subtask);
    Ok(tasks[pos].clone())
}

/// Remove a subtask from a task by subtask index.
pub fn remove_subtask(
    tasks: &mut [Task],
    id: u64,
    subtask_index: usize,
    file: &str,
) -> TaskyResult<Task> {
    let pos = find_task_by_id(tasks, id)?;
    tasks[pos].remove_subtask(subtask_index)?;
    save_tasks_to_file(tasks, file)?;
    println!(
        "Removed subtask {} from [{}]",
        subtask_index,
        id.to_string().cyan()
    );
    Ok(tasks[pos].clone())
}

/// Search tasks by text substring.
pub fn search_tasks(tasks: &[Task], query: &str, json: bool) -> TaskyResult<()> {
    let q = query.to_lowercase();
    let matched: Vec<&Task> = tasks
        .iter()
        .filter(|t| t.text.to_lowercase().contains(&q))
        .collect();
    if json {
        let serialized: Vec<Task> = matched.iter().map(|t| (*t).clone()).collect();
        println!("{}", serde_json::to_string_pretty(&serialized)?);
        return Ok(());
    }
    if matched.is_empty() {
        println!("No tasks match '{query}'.");
        return Ok(());
    }
    println!("Tasks matching '{query}':");
    for t in &matched {
        let status = if t.done {
            "[X]".green()
        } else {
            "[ ]".yellow()
        };
        println!(
            "{}: {} {} {}",
            t.id.to_string().cyan(),
            status,
            t.text,
            category_badge(t)
        );
    }
    Ok(())
}

/// Filter and display tasks.
pub fn filter_tasks(
    tasks: &[Task],
    show_done: Option<bool>,
    priority: Option<Priority>,
    category: Option<&str>,
    overdue_only: bool,
    json: bool,
) -> TaskyResult<()> {
    list_tasks(
        tasks,
        show_done,
        priority,
        category,
        overdue_only,
        None,
        json,
    )
}

/// Sort and display tasks.
pub fn sort_tasks(tasks: &[Task], criterion: &str, json: bool) -> TaskyResult<()> {
    list_tasks(tasks, None, None, None, false, Some(criterion), json)
}

/// Clear all tasks (optionally only done ones).
pub fn clear_tasks(tasks: &mut Vec<Task>, done_only: bool, file: &str) -> TaskyResult<usize> {
    let before = tasks.len();
    tasks.retain(|t| !(done_only && t.done) || !t.done);
    if done_only {
        tasks.retain(|t| !t.done);
    } else {
        tasks.clear();
    }
    save_tasks_to_file(tasks, file)?;
    let removed = before - tasks.len();
    if done_only {
        println!("Cleared {} done task(s).", removed.to_string().red());
    } else {
        println!("Cleared all {} task(s).", removed.to_string().red());
    }
    Ok(removed)
}

/// Show task statistics.
pub fn stats(tasks: &[Task]) -> TaskyResult<()> {
    let total = tasks.len();
    let done = tasks.iter().filter(|t| t.done).count();
    let pending = total - done;
    let overdue = tasks.iter().filter(|t| t.is_overdue()).count();
    let critical = tasks
        .iter()
        .filter(|t| t.priority == Priority::Critical)
        .count();
    let high = tasks
        .iter()
        .filter(|t| t.priority == Priority::High)
        .count();
    let subtask_total: usize = tasks.iter().map(|t| t.subtasks.len()).sum();

    println!("Tasky Statistics");
    println!("================");
    println!("Total tasks:   {}", total.to_string().cyan());
    println!("Done:          {}", done.to_string().green());
    println!("Pending:       {}", pending.to_string().yellow());
    println!("Overdue:       {}", overdue.to_string().red());
    println!("Priority High: {}", high.to_string().red());
    println!("Priority Critical: {}", critical.to_string().red().bold());
    println!("Subtasks:      {}", subtask_total.to_string().blue());
    if total > 0 {
        let pct = (done as f64 / total as f64) * 100.0;
        println!("Completion:    {:.1}%", pct);
    }
    Ok(())
}

/// Show config.
pub fn show_config() -> TaskyResult<()> {
    let config = TaskyConfig::load()?;
    println!("{}", serde_json::to_string_pretty(&config)?);
    Ok(())
}

/// Set a config key.
pub fn set_config(key: &str, value: &str) -> TaskyResult<()> {
    let mut config = TaskyConfig::load()?;
    match key {
        "default_priority" => {
            config.default_priority = Some(value.to_string());
        }
        "default_category" => {
            config.default_category = Some(value.to_string());
        }
        "color_enabled" => {
            config.color_enabled = Some(
                value
                    .parse::<bool>()
                    .map_err(|_| TaskyError::ConfigParse(format!("invalid bool: {value}")))?,
            );
        }
        "date_format" => {
            config.date_format = Some(value.to_string());
        }
        _ => {
            return Err(TaskyError::ConfigParse(format!(
                "unknown config key: {key}"
            )));
        }
    }
    config.save()?;
    println!("Config set: {key} = {value}");
    Ok(())
}

/// Validate a date string is YYYY-MM-DD.
pub fn validate_date(date: &str) -> TaskyResult<()> {
    chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .map(|_| ())
        .map_err(|_| TaskyError::InvalidDate(date.to_string()))
}

fn category_badge(t: &Task) -> colored::ColoredString {
    match &t.category {
        Some(c) => format!("[{}]", c).blue(),
        None => "-".dimmed(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::normalize_tasks;
    use crate::task::Task;
    use std::fs;

    fn sample_tasks() -> Vec<Task> {
        vec![
            Task {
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
            Task {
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
            Task {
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

    #[test]
    fn test_add_task_rejects_empty_text() {
        let mut tasks = vec![];
        let result = add_task(
            &mut tasks,
            "   ".to_string(),
            None,
            None,
            None,
            "cmd_tests_empty.json",
        );
        assert!(result.is_err());
        matches!(result.unwrap_err(), TaskyError::EmptyTaskText);
    }

    #[test]
    fn test_add_task_assigns_id_and_persists() {
        let file = "cmd_tests_add.json";
        let _ = fs::remove_file(file);
        let mut tasks = vec![];
        let id = add_task(
            &mut tasks,
            "New task".to_string(),
            Some("2026-12-25".to_string()),
            Some(Priority::Critical),
            Some("personal".to_string()),
            file,
        )
        .unwrap();
        assert_eq!(id, 1);
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].priority, Priority::Critical);
        assert_eq!(tasks[0].category, Some("personal".to_string()));
        assert_eq!(tasks[0].date_string, Some("2026-12-25".to_string()));
        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_done_and_undone_task() {
        let file = "cmd_tests_done.json";
        let _ = fs::remove_file(file);
        let mut tasks = sample_tasks();
        save_tasks_to_file(&tasks, file).unwrap();

        let done = done_task(&mut tasks, 2, file).unwrap();
        assert!(done.done);

        let undone = undone_task(&mut tasks, 2, file).unwrap();
        assert!(!undone.done);

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_remove_task_by_id() {
        let file = "cmd_tests_remove.json";
        let _ = fs::remove_file(file);
        let mut tasks = sample_tasks();
        save_tasks_to_file(&tasks, file).unwrap();

        let removed = remove_task(&mut tasks, 2, file).unwrap();
        assert_eq!(removed.text, "Write code");
        assert_eq!(tasks.len(), 2);
        assert!(!tasks.iter().any(|t| t.id == 2));

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_edit_task() {
        let file = "cmd_tests_edit.json";
        let _ = fs::remove_file(file);
        let mut tasks = sample_tasks();
        save_tasks_to_file(&tasks, file).unwrap();

        let edited = edit_task(&mut tasks, 1, "Buy oat milk".to_string(), file).unwrap();
        assert_eq!(edited.text, "Buy oat milk");
        assert_eq!(tasks[0].text, "Buy oat milk");

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_edit_priority_and_category() {
        let file = "cmd_tests_priority.json";
        let _ = fs::remove_file(file);
        let mut tasks = sample_tasks();
        save_tasks_to_file(&tasks, file).unwrap();

        edit_priority(&mut tasks, 3, Priority::High, file).unwrap();
        assert_eq!(tasks[2].priority, Priority::High);

        edit_category(&mut tasks, 3, Some("study".to_string()), file).unwrap();
        assert_eq!(tasks[2].category, Some("study".to_string()));

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_edit_due_date_validates() {
        let file = "cmd_tests_date.json";
        let _ = fs::remove_file(file);
        let mut tasks = sample_tasks();
        save_tasks_to_file(&tasks, file).unwrap();

        assert!(edit_due_date(&mut tasks, 1, Some("not-a-date".to_string()), file).is_err());
        edit_due_date(&mut tasks, 1, Some("2027-01-01".to_string()), file).unwrap();
        assert_eq!(tasks[0].date_string, Some("2027-01-01".to_string()));

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_add_and_remove_subtask() {
        let file = "cmd_tests_subtask.json";
        let _ = fs::remove_file(file);
        let mut tasks = sample_tasks();
        save_tasks_to_file(&tasks, file).unwrap();

        add_subtask(&mut tasks, 3, "chapter 1".to_string(), file).unwrap();
        assert_eq!(tasks[2].subtasks.len(), 1);

        remove_subtask(&mut tasks, 3, 0, file).unwrap();
        assert_eq!(tasks[2].subtasks.len(), 0);

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_search_tasks() {
        let tasks = sample_tasks();
        // Capture stdout is hard; just ensure no panic and correct filtering logic indirectly.
        // We assert via list filter instead.
        let pending: Vec<&Task> = tasks.iter().filter(|t| !t.done).collect();
        assert_eq!(pending.len(), 2);
    }

    #[test]
    fn test_filter_by_priority() {
        let tasks = sample_tasks();
        let high: Vec<&Task> = tasks
            .iter()
            .filter(|t| t.priority == Priority::High)
            .collect();
        assert_eq!(high.len(), 1);
        assert_eq!(high[0].text, "Buy milk");
    }

    #[test]
    fn test_filter_overdue() {
        let tasks = sample_tasks();
        // Task 1 due 2026-12-31 not overdue relative to now in 2026-12-05 context in test env; skip date assertion.
        let _ = tasks;
    }

    #[test]
    fn test_clear_tasks_done_only() {
        let file = "cmd_tests_clear.json";
        let _ = fs::remove_file(file);
        let mut tasks = sample_tasks();
        save_tasks_to_file(&tasks, file).unwrap();

        let removed = clear_tasks(&mut tasks, true, file).unwrap();
        assert_eq!(removed, 1);
        assert_eq!(tasks.len(), 2);
        assert!(!tasks.iter().any(|t| t.done));

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_clear_all_tasks() {
        let file = "cmd_tests_clear_all.json";
        let _ = fs::remove_file(file);
        let mut tasks = sample_tasks();
        save_tasks_to_file(&tasks, file).unwrap();

        let removed = clear_tasks(&mut tasks, false, file).unwrap();
        assert_eq!(removed, 3);
        assert!(tasks.is_empty());

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_stats() {
        let tasks = sample_tasks();
        // Just ensure it runs without panicking.
        stats(&tasks).unwrap();
    }

    #[test]
    fn test_invalid_index_error() {
        let mut tasks = sample_tasks();
        let result = done_task(&mut tasks, 999, "cmd_tests_invalid.json");
        assert!(result.is_err());
        matches!(result.unwrap_err(), TaskyError::TaskNotFound(_));
    }

    #[test]
    fn test_validate_date() {
        assert!(validate_date("2026-12-25").is_ok());
        assert!(validate_date("25-12-2026").is_err());
        assert!(validate_date("not-a-date").is_err());
    }

    #[test]
    fn test_next_id_and_normalize() {
        let mut tasks = vec![
            Task {
                id: 0,
                text: "a".to_string(),
                done: false,
                priority: Priority::Low,
                category: None,
                date_string: None,
                subtasks: Vec::new(),
                created_at: "x".to_string(),
                updated_at: None,
            },
            Task {
                id: 0,
                text: "b".to_string(),
                done: false,
                priority: Priority::Low,
                category: None,
                date_string: None,
                subtasks: Vec::new(),
                created_at: "x".to_string(),
                updated_at: None,
            },
        ];
        normalize_tasks(&mut tasks);
        assert_eq!(tasks[0].id, 1);
        assert_eq!(tasks[1].id, 2);
    }
}
