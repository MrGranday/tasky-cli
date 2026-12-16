use chrono::{Local, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Maximum number of characters allowed in a task, category, or subtask.
pub const MAX_TEXT_LEN: usize = 4096;

/// Strip control characters and surrounding whitespace from user input.
pub fn sanitize_inline(input: &str) -> String {
    input
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .to_string()
}

/// Validate and normalize non-empty task or subtask text.
pub fn validate_text(input: &str) -> TaskyResult<String> {
    let cleaned = sanitize_inline(input);
    if cleaned.is_empty() {
        return Err(TaskyError::EmptyTaskText);
    }
    if cleaned.chars().count() > MAX_TEXT_LEN {
        return Err(TaskyError::TextTooLong { max: MAX_TEXT_LEN });
    }
    Ok(cleaned)
}

/// Priority level of a task.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Priority {
    Low,
    #[default]
    Medium,
    High,
    Critical,
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Priority::Low => write!(f, "low"),
            Priority::Medium => write!(f, "medium"),
            Priority::High => write!(f, "high"),
            Priority::Critical => write!(f, "critical"),
        }
    }
}

impl std::str::FromStr for Priority {
    type Err = TaskyError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "low" | "l" => Ok(Priority::Low),
            "medium" | "m" | "normal" => Ok(Priority::Medium),
            "high" | "h" => Ok(Priority::High),
            "critical" | "c" => Ok(Priority::Critical),
            _ => Err(TaskyError::InvalidPriority(s.to_string())),
        }
    }
}

/// A single to-do task.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Task {
    pub id: u64,
    pub text: String,
    pub done: bool,
    pub priority: Priority,
    pub category: Option<String>,
    pub date_string: Option<String>,
    pub subtasks: Vec<String>,
    pub created_at: String,
    pub updated_at: Option<String>,
}

impl Task {
    /// Create a new pending task.
    pub fn new(text: String, date_string: Option<String>) -> Self {
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        Self {
            id: 0, // assigned by storage on persist
            text,
            done: false,
            priority: Priority::default(),
            category: None,
            date_string,
            subtasks: Vec::new(),
            created_at: now.clone(),
            updated_at: Some(now),
        }
    }

    pub fn mark_done(&mut self) {
        self.done = true;
        self.updated_at = Some(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
    }

    pub fn mark_pending(&mut self) {
        self.done = false;
        self.updated_at = Some(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
    }

    pub fn add_subtask(&mut self, subtask: String) {
        if !subtask.trim().is_empty() && !self.subtasks.contains(&subtask) {
            self.subtasks.push(subtask);
        }
        self.updated_at = Some(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
    }

    pub fn remove_subtask(&mut self, index: usize) -> Result<(), TaskyError> {
        if index < self.subtasks.len() {
            self.subtasks.remove(index);
            self.updated_at = Some(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
            Ok(())
        } else {
            Err(TaskyError::InvalidSubtaskIndex(index))
        }
    }

    pub fn is_overdue(&self) -> bool {
        if self.done {
            return false;
        }
        let Some(date) = self.date_string.as_deref() else {
            return false;
        };
        match NaiveDate::parse_from_str(date, "%Y-%m-%d") {
            Ok(due) => due < Local::now().date_naive(),
            Err(_) => false,
        }
    }

    pub fn completed_subtasks(&self) -> usize {
        // Subtasks are tracked as text; completion is implied by parent task done state.
        // Kept as a hook for future per-subtask tracking.
        0
    }

    pub fn total_subtasks(&self) -> usize {
        self.subtasks.len()
    }
}

/// Domain-level errors for Tasky.
#[derive(Debug)]
pub enum TaskyError {
    Io(std::io::Error),
    SerdeJson(serde_json::Error),
    InvalidIndex(usize),
    InvalidSubtaskIndex(usize),
    InvalidPriority(String),
    InvalidDate(String),
    InvalidSortCriterion(String),
    TaskNotFound(u64),
    EmptyTaskText,
    EmptySearchQuery,
    TextTooLong { max: usize },
    DuplicateSubtask(String),
    CorruptData { path: String, message: String },
    ConfigParse(String),
    FileLocked(String),
    CargoNotFound,
    UpdateFailed(String),
    InvalidSyncId(String),
    UnknownTaskUid(String),
    ClockOverflow,
    StaleStamp,
    TimestampOutOfRange(u64),
}

impl fmt::Display for TaskyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskyError::Io(e) => write!(f, "I/O error: {e}"),
            TaskyError::SerdeJson(e) => write!(f, "serialization error: {e}"),
            TaskyError::InvalidIndex(i) => write!(f, "invalid task index: {i}"),
            TaskyError::InvalidSubtaskIndex(i) => write!(f, "invalid subtask index: {i}"),
            TaskyError::InvalidPriority(p) => write!(
                f,
                "invalid priority '{p}' (use low, medium, high, critical)"
            ),
            TaskyError::InvalidDate(d) => write!(f, "invalid date '{d}' (use YYYY-MM-DD)"),
            TaskyError::InvalidSortCriterion(s) => write!(
                f,
                "invalid sort criterion '{s}' (use id, text, priority, date, category, done)"
            ),
            TaskyError::TaskNotFound(id) => write!(f, "task with id {id} not found"),
            TaskyError::EmptyTaskText => write!(f, "task text must not be empty"),
            TaskyError::EmptySearchQuery => write!(f, "search query must not be empty"),
            TaskyError::TextTooLong { max } => {
                write!(f, "task text is too long (maximum {max} characters)")
            }
            TaskyError::DuplicateSubtask(s) => write!(f, "subtask '{s}' already exists"),
            TaskyError::CorruptData { path, message } => write!(
                f,
                "could not read task data from '{path}': {message}\n\
                 hint: restore a valid backup, or remove the file to start fresh"
            ),
            TaskyError::ConfigParse(e) => write!(f, "config parse error: {e}"),
            TaskyError::FileLocked(p) => write!(f, "file is locked: {p}"),
            TaskyError::CargoNotFound => write!(
                f,
                "cargo was not found on PATH (install Rust from https://rustup.rs and try again)"
            ),
            TaskyError::UpdateFailed(message) => write!(f, "update failed: {message}"),
            TaskyError::InvalidSyncId(id) => write!(f, "invalid sync id '{id}'"),
            TaskyError::UnknownTaskUid(uid) => write!(f, "task with uid {uid} not found"),
            TaskyError::ClockOverflow => {
                write!(f, "sync clock overflow: too many events in one millisecond")
            }
            TaskyError::StaleStamp => write!(
                f,
                "sync stamp is not newer than the replica state \
                 (observe merged state with Clock::observe before writing)"
            ),
            TaskyError::TimestampOutOfRange(ms) => {
                write!(f, "sync timestamp {ms} ms is out of range")
            }
        }
    }
}

impl std::error::Error for TaskyError {}

impl From<std::io::Error> for TaskyError {
    fn from(e: std::io::Error) -> Self {
        TaskyError::Io(e)
    }
}

impl From<serde_json::Error> for TaskyError {
    fn from(e: serde_json::Error) -> Self {
        TaskyError::SerdeJson(e)
    }
}

pub type TaskyResult<T> = Result<T, TaskyError>;
