use crate::task::{Task, TaskyError, TaskyResult};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

static TASKS_FILE: OnceLock<String> = OnceLock::new();
static CONFIG_FILE: OnceLock<String> = OnceLock::new();

/// Runtime configuration for Tasky.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct TaskyConfig {
    pub default_priority: Option<String>,
    pub default_category: Option<String>,
    pub color_enabled: Option<bool>,
    pub date_format: Option<String>,
}

impl TaskyConfig {
    pub fn load() -> TaskyResult<Self> {
        let path = config_file();
        if Path::new(&path).exists() {
            let content = fs::read_to_string(&path)?;
            let config: TaskyConfig = serde_json::from_str(&content)
                .map_err(|e| crate::task::TaskyError::ConfigParse(e.to_string()))?;
            Ok(config)
        } else {
            Ok(TaskyConfig::default())
        }
    }

    pub fn save(&self) -> TaskyResult<()> {
        let path = config_file();
        if let Some(parent) = Path::new(&path).parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        atomic_write(&path, &json)
    }
}

/// Write a file durably via a unique temp file, fsync, and rename.
fn atomic_write(path: &str, contents: &str) -> TaskyResult<()> {
    use std::io::Write;

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = format!("{path}.{}.{}.tmp", std::process::id(), nanos);

    let write_result = (|| -> TaskyResult<()> {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)?;
        Ok(())
    })();

    if write_result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    write_result?;

    #[cfg(unix)]
    if let Some(dir) = Path::new(path)
        .parent()
        .and_then(|parent| fs::File::open(parent).ok())
    {
        let _ = dir.sync_all();
    }

    Ok(())
}

/// Set a custom tasks file path (mainly for tests).
pub fn set_tasks_file(path: &str) {
    let _ = TASKS_FILE.set(path.to_string());
}

/// Set a custom config file path (mainly for tests).
pub fn set_config_file(path: &str) {
    let _ = CONFIG_FILE.set(path.to_string());
}

/// Get current tasks file, defaults to "tasks.json".
pub fn tasks_file() -> String {
    TASKS_FILE
        .get()
        .cloned()
        .unwrap_or_else(|| "tasks.json".to_string())
}

/// Get current config file path.
pub fn config_file() -> String {
    CONFIG_FILE
        .get()
        .cloned()
        .unwrap_or_else(|| ".tasky_config.json".to_string())
}

/// Load tasks from the configured file.
pub fn load_tasks() -> TaskyResult<Vec<Task>> {
    load_tasks_from_file(&tasks_file())
}

/// Load tasks from a specific file.
pub fn load_tasks_from_file(file: &str) -> TaskyResult<Vec<Task>> {
    match fs::read_to_string(file) {
        Ok(content) => {
            if content.trim().is_empty() {
                Ok(vec![])
            } else {
                let tasks: Vec<Task> =
                    serde_json::from_str(&content).map_err(|e| TaskyError::CorruptData {
                        path: file.to_string(),
                        message: e.to_string(),
                    })?;
                Ok(tasks)
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(e.into()),
    }
}

/// Save tasks atomically: write to a temp file then rename.
pub fn save_tasks(tasks: &[Task]) -> TaskyResult<()> {
    save_tasks_to_file(tasks, &tasks_file())
}

/// Save tasks atomically to a specific file.
pub fn save_tasks_to_file(tasks: &[Task], file: &str) -> TaskyResult<()> {
    let json = serde_json::to_string_pretty(tasks)?;
    atomic_write(file, &json)
}

/// Repair missing or duplicate IDs and fill in a missing updated_at timestamp.
///
/// Existing non-zero, unique IDs are kept stable. Any zero or duplicate ID is
/// reassigned from the running maximum so the result is always unique.
pub fn normalize_tasks(tasks: &mut [Task]) {
    use std::collections::HashSet;

    let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let mut seen: HashSet<u64> = HashSet::new();
    let mut next = tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;

    for task in tasks.iter_mut() {
        if task.id == 0 || !seen.insert(task.id) {
            while seen.contains(&next) {
                next += 1;
            }
            task.id = next;
            seen.insert(next);
            next += 1;
        }
        if task.updated_at.is_none() {
            task.updated_at = Some(now.clone());
        }
    }
}

/// Return the next available ID for a new task.
pub fn next_id(tasks: &[Task]) -> u64 {
    tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1
}

/// Append a task, assign it an ID, normalize, and persist.
pub fn add_task_persisted(tasks: &mut Vec<Task>, mut task: Task, file: &str) -> TaskyResult<u64> {
    if task.text.trim().is_empty() {
        return Err(crate::task::TaskyError::EmptyTaskText);
    }
    task.id = next_id(tasks);
    task.updated_at = Some(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
    tasks.push(task);
    normalize_tasks(tasks);
    save_tasks_to_file(tasks, file)?;
    Ok(tasks.last().map(|t| t.id).unwrap_or(0))
}

/// Find a task by ID.
pub fn find_task_by_id(tasks: &[Task], id: u64) -> TaskyResult<usize> {
    tasks
        .iter()
        .position(|t| t.id == id)
        .ok_or(TaskyError::TaskNotFound(id))
}

/// Find a task by zero-based index.
pub fn find_task_by_index(tasks: &[Task], index: usize) -> TaskyResult<usize> {
    if index < tasks.len() {
        Ok(index)
    } else {
        Err(crate::task::TaskyError::InvalidIndex(index))
    }
}

/// Remove a task by ID and persist.
pub fn remove_task_by_id(tasks: &mut Vec<Task>, id: u64, file: &str) -> TaskyResult<Task> {
    let pos = find_task_by_id(tasks, id)?;
    let task = tasks.remove(pos);
    save_tasks_to_file(tasks, file)?;
    Ok(task)
}

/// Remove a task by zero-based index and persist.
pub fn remove_task_by_index(tasks: &mut Vec<Task>, index: usize, file: &str) -> TaskyResult<Task> {
    let pos = find_task_by_index(tasks, index)?;
    let task = tasks.remove(pos);
    save_tasks_to_file(tasks, file)?;
    Ok(task)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::task::{Priority, Task};
    use std::fs;

    #[test]
    fn test_load_tasks_from_file_not_found_returns_empty() {
        let file = "storage_nonexistent_test.json";
        let _ = fs::remove_file(file);
        let result = load_tasks_from_file(file);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0);
        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_save_and_load_roundtrip() {
        let file = "storage_roundtrip_test.json";
        let _ = fs::remove_file(file);
        let tasks = vec![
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
                date_string: None,
                subtasks: Vec::new(),
                created_at: "2026-12-01 09:00:00".to_string(),
                updated_at: None,
            },
        ];
        assert!(save_tasks_to_file(&tasks, file).is_ok());
        let loaded = load_tasks_from_file(file).unwrap();
        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].text, "Buy milk");
        assert!(loaded[1].done);
        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_next_id_empty() {
        assert_eq!(next_id(&[]), 1);
    }

    #[test]
    fn test_next_id_existing() {
        let tasks = vec![
            Task {
                id: 5,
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
                id: 2,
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
        assert_eq!(next_id(&tasks), 6);
    }

    #[test]
    fn test_find_task_by_id() {
        let tasks = vec![
            Task {
                id: 10,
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
                id: 20,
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
        assert_eq!(find_task_by_id(&tasks, 20).unwrap(), 1);
        assert!(find_task_by_id(&tasks, 99).is_err());
    }

    #[test]
    fn test_remove_task_by_id() {
        let file = "storage_remove_test.json";
        let _ = fs::remove_file(file);
        let mut tasks = vec![
            Task {
                id: 1,
                text: "keep".to_string(),
                done: false,
                priority: Priority::Low,
                category: None,
                date_string: None,
                subtasks: Vec::new(),
                created_at: "x".to_string(),
                updated_at: None,
            },
            Task {
                id: 2,
                text: "gone".to_string(),
                done: false,
                priority: Priority::Low,
                category: None,
                date_string: None,
                subtasks: Vec::new(),
                created_at: "x".to_string(),
                updated_at: None,
            },
        ];
        let removed = remove_task_by_id(&mut tasks, 2, file).unwrap();
        assert_eq!(removed.text, "gone");
        assert_eq!(tasks.len(), 1);
        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_normalize_tasks_assigns_ids() {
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
    fn test_add_task_persisted_rejects_empty_text() {
        let file = "storage_add_empty_test.json";
        let _ = fs::remove_file(file);
        let mut tasks = vec![];
        let task = Task::new("".to_string(), None);
        let result = add_task_persisted(&mut tasks, task, file);
        assert!(result.is_err());
        matches!(result.unwrap_err(), crate::task::TaskyError::EmptyTaskText);
        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_config_save_and_load() {
        let file = "storage_config_test.json";
        let _ = fs::remove_file(file);
        set_config_file(file);
        let config = TaskyConfig {
            default_priority: Some("high".to_string()),
            color_enabled: Some(true),
            ..Default::default()
        };
        assert!(config.save().is_ok());
        let loaded = TaskyConfig::load().unwrap();
        assert_eq!(loaded.default_priority, Some("high".to_string()));
        assert_eq!(loaded.color_enabled, Some(true));
        let _ = fs::remove_file(file);
    }

    fn task_with_id(id: u64) -> Task {
        Task {
            id,
            text: format!("task {id}"),
            done: false,
            priority: Priority::Low,
            category: None,
            date_string: None,
            subtasks: Vec::new(),
            created_at: "x".to_string(),
            updated_at: None,
        }
    }

    #[test]
    fn test_normalize_tasks_repairs_duplicate_ids() {
        let mut tasks = vec![task_with_id(0), task_with_id(1)];
        normalize_tasks(&mut tasks);
        assert_eq!(tasks[0].id, 2);
        assert_eq!(tasks[1].id, 1);

        let mut tasks = vec![task_with_id(1), task_with_id(2), task_with_id(2)];
        normalize_tasks(&mut tasks);
        assert_eq!(
            tasks.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
    }

    #[test]
    fn test_load_corrupt_file_reports_corrupt_data() {
        let file = "storage_corrupt_test.json";
        fs::write(file, "{ this is not json").unwrap();
        let result = load_tasks_from_file(file);
        assert!(matches!(
            result,
            Err(crate::task::TaskyError::CorruptData { .. })
        ));
        let _ = fs::remove_file(file);
    }

    #[test]
    fn test_atomic_save_leaves_no_temp_files() {
        let file = "storage_atomic_test.json";
        let _ = fs::remove_file(file);
        assert!(save_tasks_to_file(&[task_with_id(1)], file).is_ok());
        assert!(save_tasks_to_file(&[task_with_id(1), task_with_id(2)], file).is_ok());
        let loaded = load_tasks_from_file(file).unwrap();
        assert_eq!(loaded.len(), 2);
        let leftovers: Vec<_> = fs::read_dir(".")
            .unwrap()
            .filter_map(|entry| entry.ok())
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("storage_atomic_test.json.")
            })
            .collect();
        assert!(leftovers.is_empty());
        let _ = fs::remove_file(file);
    }
}
