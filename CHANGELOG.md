# Changelog

All notable changes to Tasky CLI are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Global `--no-color` flag to disable colored output, in addition to the
  existing `NO_COLOR` environment variable and `color_enabled = false` config.
- Command aliases `ls`, `do`, `undo`, `rm` for `list`, `done`, `undone`, `remove`;
  aliases are shown in `--help`.
- `list --limit <N>` caps the number of displayed tasks, applied after
  filtering and sorting, for both table and `--json` output.
- `list --reverse` reverses the display order, applied after filtering and
  sorting, for both table and `--json` output.

### Planned

- Task dependencies and blocking relationships
- Recurring tasks and calendar expressions
- Full-text search index and fuzzy matching
- Import/export formats (CSV, YAML, Markdown)
- Interactive TUI mode

## [0.6.0] - 2026-12-05

### Added

- `update` command to install the latest crates.io release, with `--check` to
  only compare the current and latest versions.
- Self-update installs via `cargo install --force`; on Windows it runs from a
  detached process after exit so the running executable can be replaced.

## [0.5.1] - 2026-12-05

### Added

- `stats --json` for machine-readable statistics.
- `config get <key>` and `config unset <key>`.
- Search now matches task text, category, and subtasks.
- Friendly onboarding message when the store is empty.

### Fixed

- Errors are printed as readable messages (`error: ...`) with exit code 1
  instead of Rust `Debug` output.
- `add`/`due` reject invalid dates; `edit`/`add` trim and strip control
  characters; text length is capped at 4096 characters.
- `subtask-remove` is consistently 1-based and duplicate subtasks are rejected.
- Duplicate task IDs are repaired on load; corrupt `tasks.json` reports a
  recoverable error with guidance.
- Unknown `--sort` values are rejected instead of silently ignored.
- Configured defaults (`default_priority`, `default_category`) are applied, and
  `config set` validates values.
- `color_enabled` and `date_format` from config are honored; `NO_COLOR` is
  respected.
- Table columns align after sanitization, long text is truncated, and empty
  categories/priorities render predictably.

## [0.5.0] - 2026-12-05

### Added

- Domain model with `Task`, `Priority`, `TaskyError`, and `TaskyResult`.
- Result-based error handling across every command; user input is validated.
- Priorities (`low`, `medium`, `high`, `critical`) and categories on tasks.
- Due dates with `YYYY-MM-DD` validation and overdue highlighting.
- Subtasks per task (`subtask-add`, `subtask-remove`).
- `search`, `filter`, `sort`, `stats`, `clear`, and `config get/set` commands.
- JSON output (`--json`) for `list`, `filter`, `search`, and `sort`.
- Atomic persistence (temp file + rename) for `tasks.json`.
- Unit and integration test suite covering happy paths and error paths.
- CI matrix for Ubuntu and Windows running build, clippy, fmt, and tests.
- Enterprise contributing guide, issue templates, PR template, security policy,
  code of conduct, CODEOWNERS, and an `ISSUES.md` registry.

### Changed

- Rewrote the CLI around clap subcommands with structured arguments.
- Migrated storage helpers to return `TaskyResult` instead of panicking.
- Refactored commands to operate on slices where mutation of the vector is not required.

### Fixed

- Invalid task and subtask indices now return descriptive errors instead of panicking.
- Empty task text is rejected before persistence.
- Config parsing errors are surfaced instead of silently ignored.

## [0.4.0] - 2025-09-04

### Added

- Initial structured release with priorities, due dates, and JSON output.
