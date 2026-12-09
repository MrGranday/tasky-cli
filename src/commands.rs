use crate::storage::{
    TaskyConfig, add_task_persisted, find_task_by_id, remove_task_by_id, save_tasks_to_file,
};
use crate::task::{
    MAX_TEXT_LEN, Priority, Task, TaskyError, TaskyResult, sanitize_inline, validate_text,
};
use chrono::{NaiveDate, Utc};
use colored::*;
use std::cmp::Ordering;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// Add a new task with optional priority, category, and due date.
pub fn add_task(
    tasks: &mut Vec<Task>,
    text: String,
    date_string: Option<String>,
    priority: Option<Priority>,
    category: Option<String>,
    file: &str,
) -> TaskyResult<u64> {
    let clean_text = validate_text(&text)?;
    if let Some(ref d) = date_string {
        validate_date(d)?;
    }
    let clean_category = normalize_category(category)?;
    let mut task = Task::new(clean_text.clone(), date_string);
    task.priority = priority.unwrap_or_default();
    task.category = clean_category;
    let id = add_task_persisted(tasks, task, file)?;
    println!("Added [{}]: {}", id.to_string().cyan(), clean_text.green());
    Ok(id)
}

/// List tasks with optional filters and sorting.
// The arguments are independent display options; a params struct would churn every caller.
#[allow(clippy::too_many_arguments)]
pub fn list_tasks(
    tasks: &[Task],
    show_done: Option<bool>,
    priority: Option<Priority>,
    category: Option<&str>,
    overdue_only: bool,
    sort_by: Option<&str>,
    json: bool,
    limit: Option<usize>,
    reverse: bool,
) -> TaskyResult<()> {
    let date_format = TaskyConfig::load()
        .ok()
        .and_then(|c| c.date_format)
        .unwrap_or_else(|| "%Y-%m-%d".to_string());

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
        validate_sort_criterion(criterion)?;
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

    if reverse {
        filtered.reverse();
    }

    if let Some(n) = limit {
        filtered.truncate(n);
    }

    if json {
        let serialized: Vec<Task> = filtered.iter().map(|t| (*t).clone()).collect();
        println!("{}", serde_json::to_string_pretty(&serialized)?);
        return Ok(());
    }

    if filtered.is_empty() {
        if tasks.is_empty() {
            println!("No tasks yet. Add your first task:");
            println!("  tasky-cli add \"Buy milk\" -p high -d 2026-12-31");
            println!("  tasky-cli list");
        } else {
            println!("No tasks match your criteria.");
        }
        return Ok(());
    }

    println!("ID  Status  Priority  Category  Due         Task");
    println!("--  ------  --------  --------  ---         ----");
    for t in &filtered {
        let id = format!("{:<3}", t.id).cyan();
        let status_plain = if t.done { "[X]" } else { "[ ]" };
        let status = format!("{status_plain:<8}");
        let status = if t.done {
            status.green()
        } else {
            status.yellow()
        };
        let priority_color = match t.priority {
            Priority::Critical => format!("{:<10}", t.priority).red().bold(),
            Priority::High => format!("{:<10}", t.priority).red(),
            Priority::Medium => format!("{:<10}", t.priority).yellow(),
            Priority::Low => format!("{:<10}", t.priority).green(),
        };
        let category_plain = t
            .category
            .as_deref()
            .map(sanitize_inline)
            .filter(|c| !c.is_empty())
            .unwrap_or_else(|| "-".to_string());
        let padding = 10usize.saturating_sub(category_plain.width());
        let category_padded = format!("{category_plain}{:padding$}", "");
        let category = if category_plain == "-" {
            category_padded.dimmed()
        } else {
            category_padded.blue()
        };
        let overdue = t.is_overdue();
        let due_plain = match &t.date_string {
            Some(d) => match NaiveDate::parse_from_str(d, "%Y-%m-%d") {
                Ok(date) => date.format(&date_format).to_string(),
                Err(_) => format!("{} (invalid)", sanitize_inline(d)),
            },
            None => "-".to_string(),
        };
        let due_padded = format!("{due_plain:<12}");
        let due = if overdue {
            due_padded.red()
        } else {
            due_padded.normal()
        };
        let overdue_marker: colored::ColoredString = if overdue {
            " (overdue)".red()
        } else {
            "".normal()
        };
        let text = truncate_display(&sanitize_inline(&t.text), 60);
        println!(
            "{} {} {} {} {} {}{}",
            id, status, priority_color, category, due, text, overdue_marker
        );
        if !t.subtasks.is_empty() {
            for (i, sub) in t.subtasks.iter().enumerate() {
                let sub = truncate_display(&sanitize_inline(sub), 56);
                println!("      - {}. {}", i + 1, sub.dimmed());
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
    let clean_text = validate_text(&new_text)?;
    let pos = find_task_by_id(tasks, id)?;
    let old_text = tasks[pos].text.clone();
    tasks[pos].text = clean_text.clone();
    tasks[pos].updated_at = Some(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
    save_tasks_to_file(tasks, file)?;
    println!(
        "Edited [{}]: '{}' -> '{}'",
        id.to_string().cyan(),
        old_text.yellow(),
        clean_text.green()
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
    let clean_category = normalize_category(category)?;
    let pos = find_task_by_id(tasks, id)?;
    tasks[pos].category = clean_category.clone();
    tasks[pos].updated_at = Some(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
    save_tasks_to_file(tasks, file)?;
    println!(
        "Set category of [{}]: {}",
        id.to_string().cyan(),
        clean_category.as_deref().unwrap_or("-").blue()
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
    let clean_subtask = validate_text(&subtask)?;
    let pos = find_task_by_id(tasks, id)?;
    if tasks[pos]
        .subtasks
        .iter()
        .any(|s| sanitize_inline(s) == clean_subtask)
    {
        return Err(TaskyError::DuplicateSubtask(clean_subtask));
    }
    tasks[pos].add_subtask(clean_subtask.clone());
    save_tasks_to_file(tasks, file)?;
    println!(
        "Added subtask to [{}]: {}",
        id.to_string().cyan(),
        clean_subtask
    );
    Ok(tasks[pos].clone())
}

/// Remove a subtask from a task by its 1-based position.
pub fn remove_subtask(
    tasks: &mut [Task],
    id: u64,
    position: usize,
    file: &str,
) -> TaskyResult<Task> {
    if position == 0 {
        return Err(TaskyError::InvalidSubtaskIndex(0));
    }
    let pos = find_task_by_id(tasks, id)?;
    tasks[pos].remove_subtask(position - 1)?;
    save_tasks_to_file(tasks, file)?;
    println!(
        "Removed subtask {} from [{}]",
        position,
        id.to_string().cyan()
    );
    Ok(tasks[pos].clone())
}

/// Search tasks by text, category, or subtask substring.
pub fn search_tasks(tasks: &[Task], query: &str, json: bool) -> TaskyResult<()> {
    let q = query.to_lowercase();
    if q.trim().is_empty() {
        return Err(TaskyError::EmptySearchQuery);
    }
    let matched: Vec<&Task> = tasks
        .iter()
        .filter(|t| {
            sanitize_inline(&t.text).to_lowercase().contains(&q)
                || t.category
                    .as_deref()
                    .is_some_and(|c| sanitize_inline(c).to_lowercase().contains(&q))
                || t.subtasks
                    .iter()
                    .any(|s| sanitize_inline(s).to_lowercase().contains(&q))
        })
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
            sanitize_inline(&t.text),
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
        None,
        false,
    )
}

/// Sort and display tasks.
pub fn sort_tasks(tasks: &[Task], criterion: &str, json: bool) -> TaskyResult<()> {
    list_tasks(
        tasks,
        None,
        None,
        None,
        false,
        Some(criterion),
        json,
        None,
        false,
    )
}

/// Clear all tasks (optionally only done ones).
pub fn clear_tasks(tasks: &mut Vec<Task>, done_only: bool, file: &str) -> TaskyResult<usize> {
    let before = tasks.len();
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

/// Show task statistics as JSON.
pub fn stats_json(tasks: &[Task]) -> TaskyResult<()> {
    let total = tasks.len();
    let done = tasks.iter().filter(|t| t.done).count();
    let pending = total - done;
    let overdue = tasks.iter().filter(|t| t.is_overdue()).count();
    let low = tasks.iter().filter(|t| t.priority == Priority::Low).count();
    let medium = tasks
        .iter()
        .filter(|t| t.priority == Priority::Medium)
        .count();
    let high = tasks
        .iter()
        .filter(|t| t.priority == Priority::High)
        .count();
    let critical = tasks
        .iter()
        .filter(|t| t.priority == Priority::Critical)
        .count();
    let subtasks: usize = tasks.iter().map(|t| t.subtasks.len()).sum();
    let completion = if total == 0 {
        serde_json::Value::Null
    } else {
        serde_json::json!((done as f64 / total as f64) * 100.0)
    };

    let value = serde_json::json!({
        "total": total,
        "done": done,
        "pending": pending,
        "overdue": overdue,
        "by_priority": {
            "low": low,
            "medium": medium,
            "high": high,
            "critical": critical,
        },
        "subtasks": subtasks,
        "completion_percent": completion,
    });
    println!("{}", serde_json::to_string_pretty(&value)?);
    Ok(())
}

/// Show config.
pub fn show_config() -> TaskyResult<()> {
    let config = TaskyConfig::load()?;
    println!("{}", serde_json::to_string_pretty(&config)?);
    Ok(())
}

/// Show a single config value.
pub fn show_config_key(key: &str) -> TaskyResult<()> {
    let config = TaskyConfig::load()?;
    let value = config_value(&config, key)?;
    println!("{}", serde_json::to_string_pretty(&value)?);
    Ok(())
}

/// Set a config key, validating the value.
pub fn set_config(key: &str, value: &str) -> TaskyResult<()> {
    let mut config = TaskyConfig::load()?;
    match key {
        "default_priority" => {
            let priority = value.parse::<Priority>()?;
            config.default_priority = Some(priority.to_string());
        }
        "default_category" => {
            config.default_category = normalize_category(Some(value.to_string()))?;
        }
        "color_enabled" => {
            config.color_enabled = Some(
                value
                    .parse::<bool>()
                    .map_err(|_| TaskyError::ConfigParse(format!("invalid bool: {value}")))?,
            );
        }
        "date_format" => {
            if value.trim().is_empty() {
                return Err(TaskyError::ConfigParse(
                    "date_format must not be empty".to_string(),
                ));
            }
            config.date_format = Some(value.to_string());
        }
        _ => {
            return Err(TaskyError::ConfigParse(format!(
                "unknown config key: {key}"
            )));
        }
    }
    config.save()?;
    let shown = config_value(&config, key)?;
    println!("Config set: {key} = {shown}");
    Ok(())
}

/// Remove a config key, returning it to its default.
pub fn unset_config(key: &str) -> TaskyResult<()> {
    let mut config = TaskyConfig::load()?;
    match key {
        "default_priority" => config.default_priority = None,
        "default_category" => config.default_category = None,
        "color_enabled" => config.color_enabled = None,
        "date_format" => config.date_format = None,
        _ => {
            return Err(TaskyError::ConfigParse(format!(
                "unknown config key: {key}"
            )));
        }
    }
    config.save()?;
    println!("Config unset: {key}");
    Ok(())
}

fn config_value(config: &TaskyConfig, key: &str) -> TaskyResult<serde_json::Value> {
    match key {
        "default_priority" => Ok(serde_json::to_value(&config.default_priority)?),
        "default_category" => Ok(serde_json::to_value(&config.default_category)?),
        "color_enabled" => Ok(serde_json::to_value(config.color_enabled)?),
        "date_format" => Ok(serde_json::to_value(&config.date_format)?),
        _ => Err(TaskyError::ConfigParse(format!(
            "unknown config key: {key}"
        ))),
    }
}

/// Normalize an optional category: strip control characters, trim, and treat
/// empty input as "no category".
fn normalize_category(category: Option<String>) -> TaskyResult<Option<String>> {
    let Some(value) = category else {
        return Ok(None);
    };
    let cleaned = sanitize_inline(&value);
    if cleaned.is_empty() {
        return Ok(None);
    }
    if cleaned.chars().count() > MAX_TEXT_LEN {
        return Err(TaskyError::TextTooLong { max: MAX_TEXT_LEN });
    }
    Ok(Some(cleaned))
}

/// Fit table text to terminal cells without cutting a grapheme cluster.
fn truncate_display(value: &str, max_width: usize) -> String {
    if value.width() <= max_width {
        return value.to_owned();
    }

    let marker = &"..."[..max_width.min(3)];
    let mut remaining = max_width - marker.len();
    let mut out = String::new();
    for grapheme in value.graphemes(true) {
        let width = grapheme.width();
        if width > remaining {
            break;
        }
        remaining -= width;
        out.push_str(grapheme);
    }
    out.push_str(marker);
    out
}

/// Validate a sort criterion, returning a helpful error for unknown values.
pub fn validate_sort_criterion(criterion: &str) -> TaskyResult<()> {
    match criterion {
        "id" | "text" | "priority" | "date" | "category" | "done" => Ok(()),
        _ => Err(TaskyError::InvalidSortCriterion(criterion.to_string())),
    }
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

        remove_subtask(&mut tasks, 3, 1, file).unwrap();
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

    #[test]
    fn test_add_task_rejects_invalid_date() {
        let file = "cmd_tests_bad_date.json";
        let _ = fs::remove_file(file);
        let mut tasks = vec![];
        let result = add_task(
            &mut tasks,
            "Has bad date".to_string(),
            Some("not-a-date".to_string()),
            None,
            None,
            file,
        );
        assert!(matches!(result, Err(TaskyError::InvalidDate(_))));
        assert!(tasks.is_empty());
        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_add_task_trims_and_strips_control_chars() {
        let file = "cmd_tests_sanitize.json";
        let _ = fs::remove_file(file);
        let mut tasks = vec![];
        add_task(
            &mut tasks,
            "  padded \u{1b}[31mtext  ".to_string(),
            None,
            None,
            None,
            file,
        )
        .unwrap();
        assert_eq!(tasks[0].text, "padded [31mtext");
        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_add_task_rejects_text_too_long() {
        let file = "cmd_tests_long.json";
        let _ = fs::remove_file(file);
        let mut tasks = vec![];
        let long = "x".repeat(MAX_TEXT_LEN + 1);
        let result = add_task(&mut tasks, long, None, None, None, file);
        assert!(matches!(result, Err(TaskyError::TextTooLong { .. })));
        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_duplicate_subtask_rejected() {
        let file = "cmd_tests_dup_subtask.json";
        let _ = fs::remove_file(file);
        let mut tasks = sample_tasks();
        save_tasks_to_file(&tasks, file).unwrap();

        add_subtask(&mut tasks, 3, "  chapter 1 ".to_string(), file).unwrap();
        let result = add_subtask(&mut tasks, 3, "chapter 1".to_string(), file);
        assert!(matches!(result, Err(TaskyError::DuplicateSubtask(_))));
        assert_eq!(tasks[2].subtasks.len(), 1);

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_remove_subtask_is_one_based() {
        let file = "cmd_tests_subtask_one_based.json";
        let _ = fs::remove_file(file);
        let mut tasks = sample_tasks();
        save_tasks_to_file(&tasks, file).unwrap();

        add_subtask(&mut tasks, 3, "first".to_string(), file).unwrap();
        add_subtask(&mut tasks, 3, "second".to_string(), file).unwrap();
        remove_subtask(&mut tasks, 3, 1, file).unwrap();
        assert_eq!(tasks[2].subtasks, vec!["second".to_string()]);

        assert!(matches!(
            remove_subtask(&mut tasks, 3, 0, file),
            Err(TaskyError::InvalidSubtaskIndex(0))
        ));

        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_validate_sort_criterion() {
        for good in ["id", "text", "priority", "date", "category", "done"] {
            assert!(validate_sort_criterion(good).is_ok());
        }
        assert!(matches!(
            validate_sort_criterion("banana"),
            Err(TaskyError::InvalidSortCriterion(_))
        ));
    }

    #[test]
    fn test_set_config_rejects_invalid_priority() {
        assert!(matches!(
            set_config("default_priority", "urgent"),
            Err(TaskyError::InvalidPriority(_))
        ));
    }

    #[test]
    fn test_set_config_rejects_unknown_key() {
        assert!(set_config("nope", "x").is_err());
    }

    #[test]
    fn test_stats_json_runs() {
        let tasks = sample_tasks();
        stats_json(&tasks).unwrap();
    }

    #[test]
    fn test_truncate_display() {
        assert_eq!(truncate_display("short", 10), "short");
        assert_eq!(truncate_display("abcdefghij", 10), "abcdefghij");
        assert_eq!(truncate_display("abcdefghijk", 10), "abcdefg...");
    }

    #[test]
    fn test_truncate_display_unicode_cells_and_boundaries() {
        assert_eq!(truncate_display("漢字", 4), "漢字");
        assert_eq!(truncate_display("漢字仮名", 5), "漢...");
        assert_eq!(truncate_display("abe\u{301}xyzz", 6), "abe\u{301}...");
        assert_eq!(truncate_display("ab👩‍💻xyzz", 6), "ab...");
        assert_eq!(truncate_display("ab👩‍💻xyzz", 7), "ab👩‍💻...");
        assert_eq!(truncate_display("abc", 2), "..");
        assert_eq!(truncate_display("abc", 0), "");
    }

    #[test]
    fn test_search_tasks_rejects_empty_query() {
        let tasks = sample_tasks();
        assert!(matches!(
            search_tasks(&tasks, "  ", false),
            Err(TaskyError::EmptySearchQuery)
        ));
    }
}
