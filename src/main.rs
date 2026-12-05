use clap::{Parser, Subcommand};
use colored::control;
use tasky_cli::commands::{
    add_subtask, add_task, clear_tasks, done_task, edit_category, edit_due_date, edit_priority,
    edit_task, filter_tasks, list_tasks, remove_subtask, remove_task, search_tasks, set_config,
    show_config, show_config_key, sort_tasks, stats, stats_json, undone_task, unset_config,
    validate_date,
};
use tasky_cli::storage::{TaskyConfig, load_tasks, save_tasks, tasks_file};
use tasky_cli::task::{Priority, TaskyError};

#[derive(Parser)]
#[command(
    name = "tasky-cli",
    about = "Tasky CLI — an advanced, production-grade to-do list manager written in Rust",
    version = env!("CARGO_PKG_VERSION"),
    long_about = "Manage to-do lists from the terminal with priorities, categories, subtasks,\ndue dates, search, filtering, sorting, and JSON export. Tasks are stored in tasks.json."
)]
struct Args {
    /// Disable colored output.
    #[arg(long, global = true)]
    no_color: bool,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a new task.
    Add {
        /// Task description.
        text: String,
        /// Optional due date (YYYY-MM-DD).
        #[arg(long, short = 'd')]
        date: Option<String>,
        /// Priority level: low, medium, high, critical (defaults to config or medium).
        #[arg(long, short = 'p')]
        priority: Option<String>,
        /// Task category (e.g. work, personal, errands).
        #[arg(long, short = 'c')]
        category: Option<String>,
    },
    /// List tasks with optional filters, sorting, and JSON output.
    #[command(visible_alias = "ls")]
    List {
        /// Show only done tasks.
        #[arg(long, conflicts_with = "pending")]
        done: bool,
        /// Show only pending tasks.
        #[arg(long, conflicts_with = "done")]
        pending: bool,
        /// Filter by priority.
        #[arg(long)]
        priority: Option<String>,
        /// Filter by category.
        #[arg(long)]
        category: Option<String>,
        /// Show only overdue tasks.
        #[arg(long)]
        overdue: bool,
        /// Sort by: id, text, priority, date, category, done.
        #[arg(long, default_value = "id")]
        sort: String,
        /// Emit JSON instead of the table view.
        #[arg(long)]
        json: bool,
        /// Cap the number of displayed tasks.
        #[arg(long)]
        limit: Option<usize>,
        /// Reverse the display order.
        #[arg(long)]
        reverse: bool,
    },
    /// Mark a task as done.
    #[command(visible_alias = "do")]
    Done {
        /// Task ID.
        id: u64,
    },
    /// Mark a task as pending.
    #[command(visible_alias = "undo")]
    Undone {
        /// Task ID.
        id: u64,
    },
    /// Remove a task by ID.
    #[command(visible_alias = "rm")]
    Remove {
        /// Task ID.
        id: u64,
    },
    /// Edit a task's text.
    Edit {
        /// Task ID.
        id: u64,
        /// New task text.
        new_text: String,
    },
    /// Set a task's priority.
    Priority {
        /// Task ID.
        id: u64,
        /// Priority level: low, medium, high, critical.
        level: String,
    },
    /// Set or clear a task's category.
    Category {
        /// Task ID.
        id: u64,
        /// Category name (omit to clear).
        category: Option<String>,
    },
    /// Set or clear a task's due date.
    Due {
        /// Task ID.
        id: u64,
        /// Due date (YYYY-MM-DD), omit to clear.
        date: Option<String>,
    },
    /// Add a subtask to a task.
    SubtaskAdd {
        /// Task ID.
        id: u64,
        /// Subtask description.
        subtask: String,
    },
    /// Remove a subtask from a task by its position.
    SubtaskRemove {
        /// Task ID.
        id: u64,
        /// Subtask position (1-based).
        index: usize,
    },
    /// Search tasks by text substring.
    Search {
        /// Search query.
        query: String,
        /// Emit JSON.
        #[arg(long)]
        json: bool,
    },
    /// Filter tasks by criteria.
    Filter {
        /// Show only done tasks.
        #[arg(long, conflicts_with = "pending")]
        done: bool,
        /// Show only pending tasks.
        #[arg(long, conflicts_with = "done")]
        pending: bool,
        /// Filter by priority.
        #[arg(long)]
        priority: Option<String>,
        /// Filter by category.
        #[arg(long)]
        category: Option<String>,
        /// Show only overdue tasks.
        #[arg(long)]
        overdue: bool,
        /// Emit JSON.
        #[arg(long)]
        json: bool,
    },
    /// Sort tasks by a criterion.
    Sort {
        /// Criterion: id, text, priority, date, category, done.
        criterion: String,
        /// Emit JSON.
        #[arg(long)]
        json: bool,
    },
    /// Clear tasks (all, or only done with --done).
    Clear {
        /// Clear only done tasks.
        #[arg(long)]
        done: bool,
    },
    /// Show task statistics.
    Stats {
        /// Emit JSON instead of the human summary.
        #[arg(long)]
        json: bool,
    },
    /// Read or write configuration.
    Config {
        /// Get all config, get one key, or set/unset a key.
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// Update tasky-cli to the latest version on crates.io.
    Update {
        /// Only check for a newer version; do not install.
        #[arg(long)]
        check: bool,
    },
}

#[derive(Subcommand)]
enum ConfigAction {
    /// Show the full configuration, or a single key.
    Get {
        /// Optional config key to read.
        key: Option<String>,
    },
    /// Set a config key (default_priority, default_category, color_enabled, date_format).
    Set { key: String, value: String },
    /// Remove a config key, returning it to its default.
    Unset { key: String },
}

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), TaskyError> {
    let args = Args::parse();
    let config = TaskyConfig::load().unwrap_or_default();
    let color_enabled = config.color_enabled.unwrap_or(true)
        && std::env::var_os("NO_COLOR").is_none()
        && !args.no_color;
    control::set_override(color_enabled);

    let command = match args.command {
        Commands::Update { check } => return tasky_cli::update::update(check),
        command => command,
    };
    let file = tasks_file();
    let mut tasks = load_tasks()?;
    let mut dirty = false;

    macro_rules! persist {
        () => {
            if dirty {
                save_tasks(&tasks)?;
            }
        };
    }

    match command {
        Commands::Add {
            text,
            date,
            priority,
            category,
        } => {
            let pr = match priority {
                Some(value) => Some(value.parse::<Priority>()?),
                None => config
                    .default_priority
                    .as_deref()
                    .map(str::parse::<Priority>)
                    .transpose()?,
            };
            let category = category.or_else(|| config.default_category.clone());
            add_task(&mut tasks, text, date, pr, category, &file)?;
            dirty = true;
        }
        Commands::List {
            done,
            pending,
            priority,
            category,
            overdue,
            sort,
            json,
            limit,
            reverse,
        } => {
            let show_done = match (done, pending) {
                (true, _) => Some(true),
                (_, true) => Some(false),
                _ => None,
            };
            let pr = priority
                .as_deref()
                .map(|p| p.parse::<Priority>())
                .transpose()?;
            list_tasks(
                &tasks,
                show_done,
                pr,
                category.as_deref(),
                overdue,
                Some(&sort),
                json,
                limit,
                reverse,
            )?;
        }
        Commands::Done { id } => {
            done_task(&mut tasks, id, &file)?;
            dirty = true;
        }
        Commands::Undone { id } => {
            undone_task(&mut tasks, id, &file)?;
            dirty = true;
        }
        Commands::Remove { id } => {
            remove_task(&mut tasks, id, &file)?;
            dirty = true;
        }
        Commands::Edit { id, new_text } => {
            edit_task(&mut tasks, id, new_text, &file)?;
            dirty = true;
        }
        Commands::Priority { id, level } => {
            let pr = level.parse::<Priority>()?;
            edit_priority(&mut tasks, id, pr, &file)?;
            dirty = true;
        }
        Commands::Category { id, category } => {
            edit_category(&mut tasks, id, category, &file)?;
            dirty = true;
        }
        Commands::Due { id, date } => {
            if let Some(ref d) = date {
                validate_date(d)?;
            }
            edit_due_date(&mut tasks, id, date, &file)?;
            dirty = true;
        }
        Commands::SubtaskAdd { id, subtask } => {
            add_subtask(&mut tasks, id, subtask, &file)?;
            dirty = true;
        }
        Commands::SubtaskRemove { id, index } => {
            remove_subtask(&mut tasks, id, index, &file)?;
            dirty = true;
        }
        Commands::Search { query, json } => {
            search_tasks(&tasks, &query, json)?;
        }
        Commands::Filter {
            done,
            pending,
            priority,
            category,
            overdue,
            json,
        } => {
            let show_done = match (done, pending) {
                (true, _) => Some(true),
                (_, true) => Some(false),
                _ => None,
            };
            let pr = priority
                .as_deref()
                .map(|p| p.parse::<Priority>())
                .transpose()?;
            filter_tasks(&tasks, show_done, pr, category.as_deref(), overdue, json)?;
        }
        Commands::Sort { criterion, json } => {
            sort_tasks(&tasks, &criterion, json)?;
        }
        Commands::Clear { done } => {
            clear_tasks(&mut tasks, done, &file)?;
            dirty = true;
        }
        Commands::Stats { json } => {
            if json {
                stats_json(&tasks)?;
            } else {
                stats(&tasks)?;
            }
        }
        Commands::Config { action } => match action {
            ConfigAction::Get { key } => match key {
                Some(key) => show_config_key(&key)?,
                None => show_config()?,
            },
            ConfigAction::Set { key, value } => set_config(&key, &value)?,
            ConfigAction::Unset { key } => unset_config(&key)?,
        },
        Commands::Update { .. } => unreachable!("update is handled before tasks are loaded"),
    }

    persist!();
    Ok(())
}
