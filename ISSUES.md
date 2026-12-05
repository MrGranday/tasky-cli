# Tasky Issues Registry

This registry lists the tagged issues for Tasky CLI. Every issue carries labels for **experience level**, **type**, and **priority**. Use this file to find work to contribute to, and update the status as issues are claimed, in progress, or resolved.

> **Red line:** Every issue resolved via a pull request must include a test case and reference the issue number.

## Label Legend

| Label | Meaning |
|-------|---------|
| `beginner` | New to Rust/open source; small, well-scoped |
| `intermediate` | Comfortable with Rust ownership, `Result`, modules, tests |
| `advanced` | Complex domain modeling, performance, architecture |
| `bug` | Incorrect behavior or crash |
| `enhancement` | New capability |
| `documentation` | Docs only |
| `test` | Test coverage additions |
| `priority: low | medium | high | critical` | Issue priority |
| `good first issue` | Ideal first contribution |
| `help wanted` | Needs a contributor |
| `triage` | Not yet prioritized |

## Open Issues

### Beginner

| # | Title | Type | Priority | Status |
|---|-------|------|----------|--------|
| 1 | Fix typo in README "beginner-friendly" | documentation | low | open |
| 2 | Add Windows PowerShell usage examples | documentation | low | open |
| 3 | Add `--json` flag to `list` command | enhancement | low | open |
| 4 | Improve error message for invalid task index | bug | low | open |

### Intermediate

| # | Title | Type | Priority | Status |
|---|-------|------|----------|--------|
| 5 | Add priority tags (`--priority low\|medium\|high\|critical`) | enhancement | medium | open |
| 6 | Add `clear` command (all or done only) | enhancement | medium | open |
| 7 | Add `sort` command (by id, text, priority, date, category, done) | enhancement | medium | open |
| 8 | Add `filter` command (done/pending/priority/category/overdue) | enhancement | medium | open |
| 9 | Add `search` command (substring match on task text) | enhancement | medium | open |
| 10 | Add config file (`tasky-cli config get/set`) | enhancement | medium | open |
| 11 | Atomic writes for `tasks.json` (temp file + rename) | bug | high | open |
| 12 | Add unit tests for all commands | test | high | open |
| 13 | Validate due date format (`YYYY-MM-DD`) | bug | medium | open |

### Advanced

| # | Title | Type | Priority | Status |
|---|-------|------|----------|--------|
| 14 | Add subtasks (add/remove per task) | enhancement | high | open |
| 15 | Add categories with filtering | enhancement | medium | open |
| 16 | Task statistics (`tasky-cli stats`) | enhancement | low | open |
| 17 | Result-based error handling (`TaskyError`, `TaskyResult`) | refactor | critical | open |
| 18 | Custom domain model with IDs, timestamps, `Priority` enum | refactor | critical | open |
| 19 | CI matrix: Ubuntu + Windows, clippy + fmt check | chore | medium | open |
| 20 | Enterprise contributing guide + issue templates | documentation | high | open |

## Resolved Issues

| # | Title | Type | Level | PR | Status |
|---|-------|------|-------|----|--------|
| — | — | — | — | — | — |

## How to Use

1. Pick an issue marked `open` with `help wanted` or comment to claim it.
2. Create a branch: `git checkout -b <type>/<short-desc>`.
3. Implement, add tests, run `cargo test`, `cargo clippy`, `cargo fmt`.
4. Open a PR referencing the issue (e.g., "Closes #5").
5. A maintainer reviews and merges; update this registry status to `resolved`.

## How to Tag a New Issue

When opening an issue on GitHub, apply at least one label from each group:

- **Level:** `beginner` / `intermediate` / `advanced`
- **Type:** `bug` / `enhancement` / `documentation` / `test` / `refactor` / `chore`
- **Priority:** `priority: low` / `priority: medium` / `priority: high` / `priority: critical`

Use the appropriate issue template in `.github/ISSUE_TEMPLATE/`.
