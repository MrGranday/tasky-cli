# Changelog

All notable changes to Tasky CLI are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Planned

- Task dependencies and blocking relationships
- Recurring tasks and calendar expressions
- Full-text search index and fuzzy matching
- Import/export formats (CSV, YAML, Markdown)
- Interactive TUI mode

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
