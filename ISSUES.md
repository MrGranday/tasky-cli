# Tasky Issue Registry

The **GitHub issue tracker is the source of truth** for all work:
<https://github.com/MrGranday/tasky-cli/issues>

This registry documents the label taxonomy, the contributor tracks, and the
current roadmap. Every open issue is tagged with **experience level**, **type**,
and **priority** so contributors can find work that matches their skill level.

> **New here?** Start with the pinned
> [welcome issue #136](https://github.com/MrGranday/tasky-cli/issues/136).

> **Red line:** Every pull request that resolves an issue must add a test case
> and reference the issue number (for example, `Closes #42`). PRs without tests
> are not merged. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Live filtered views

| Track | Link |
|-------|------|
| Beginner | <https://github.com/MrGranday/tasky-cli/issues?q=is%3Aissue+is%3Aopen+label%3Abeginner> |
| Intermediate | <https://github.com/MrGranday/tasky-cli/issues?q=is%3Aissue+is%3Aopen+label%3Aintermediate> |
| Advanced | <https://github.com/MrGranday/tasky-cli/issues?q=is%3Aissue+is%3Aopen+label%3Aadvanced> |
| Good first issue | <https://github.com/MrGranday/tasky-cli/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22> |
| Help wanted | <https://github.com/MrGranday/tasky-cli/issues?q=is%3Aissue+is%3Aopen+label%3A%22help+wanted%22> |
| Bugs | <https://github.com/MrGranday/tasky-cli/issues?q=is%3Aissue+is%3Aopen+label%3Abug> |
| Security | <https://github.com/MrGranday/tasky-cli/issues?q=is%3Aissue+is%3Aopen+label%3Asecurity> |

## Label taxonomy

Every issue carries at least one label from each group below.

| Group | Labels |
|-------|--------|
| Experience | `beginner`, `intermediate`, `advanced` |
| Type | `bug`, `enhancement`, `documentation`, `test`, `refactor`, `chore`, `performance`, `security` |
| Priority | `priority: low`, `priority: medium`, `priority: high`, `priority: critical` |
| Status | `good first issue`, `help wanted`, `triage` |
| Area | `cli`, `api`, `persistence`, `tui`, `release`, `dependencies`, `CI/CD` |
| Scope | `epic` (tracks a multi-issue workstream) |

## Contributor tracks

### Beginner — first pull request

Small, well-scoped issues that teach the codebase, clap, tests, and the PR
process.

- #22 Add a global `--quiet` flag
- #23 Respect `NO_COLOR` and add `--no-color`
- #24 Add command aliases (`ls`, `rm`, `do`, `undo`)
- #25 First-run onboarding message
- #26 `list --limit <N>`
- #27 `list --reverse`
- #28 Normalize and validate text/category input
- #29 `config unset <key>`
- #30 Document every command and flag
- #31 Integration tests for `--help` and `--version`
- #32 `stats --json`
- #2 JSON output for PowerShell
- #9 Task priorities
- #12 Colors and icons

### Intermediate — real features and bug fixes

Requires ownership, `Result` handling, file I/O, and integration testing.

- #33 OS application-data directory
- #34 Advisory file locking
- #35 Fix `clear_tasks` `retain` logic
- #36 Fix duplicate-ID assignment
- #37 Durable, cross-platform atomic writes
- #38 Date parsing with `NaiveDate` and local time
- #39 `tasky agenda`
- #40 `tasky import` / `tasky export`
- #41 Task tags
- #42 Per-subtask completion
- #43 Task notes
- #44 `tasky undo` history
- #45 `tasky archive`
- #46 Structured logging with `tracing`
- #47 Error codes and exit codes
- #48 Fuzzy search
- #49 Batch operations
- #50 `tasky review`
- #51 Configuration precedence
- #52 Stats trends
- #53 Due times and timezones
- #54 Task dependencies
- #55 Recurring tasks
- #56 `tasky doctor`
- #57 Schema version and migrations
- #79 Corrupted JSON robustness tests
- #80 CLI snapshot / e2e tests
- #82 ANSI/control character sanitization
- #83 `--format` on every command
- #84 Interactive `$EDITOR` edit
- #10 Export and import tasks
- #11 Search and filter tasks
- #14 Config file support
- #15 Unit and integration tests
- #16 CI for Windows, Linux, macOS

### Advanced — architecture and platform work

Complex domain modeling, performance, security, and cross-cutting design.

- #58 `TaskRepository` trait and decoupled storage (epic)
- #59 `thiserror` + `anyhow` boundary
- #60 SQLite storage with migrations (epic)
- #61 Crash-safe write-ahead journal
- #62 Encryption at rest
- #63 Pluggable sync backends (epic)
- #64 Interactive TUI with ratatui (epic)
- #65 Local daemon and JSON-RPC API (epic)
- #66 Property-based tests with proptest
- #67 Fuzzing with cargo-fuzz
- #68 Criterion benchmarks
- #69 Mutation testing and coverage gate
- #70 Supply-chain hardening
- #71 Release automation
- #72 Man pages and shell completions
- #73 MSRV policy and cargo-hack matrix
- #74 mdBook docs site and ADRs
- #75 WebAssembly playground
- #76 Internationalization
- #77 Sandboxed WASM plugins (epic)
- #78 Filesystem permission and symlink hardening
- #13 Interactive mode (TUI)

## Epics

Epics group related work and are the right entry point if you want to own a
larger workstream.

| Issue | Workstream |
|-------|------------|
| #58 | Storage abstraction (`TaskRepository`) |
| #60 | SQLite backend and migrations |
| #63 | Multi-machine sync |
| #64 | Terminal UI |
| #65 | Local daemon / HTTP API |
| #77 | WASM plugin system |

## Already shipped in 0.5.0

These capabilities are implemented and covered by tests. The historical issues
remain linked for context; open follow-ups are the issues listed above.

| Capability | Status |
|------------|--------|
| Priorities, categories, due dates | Shipped |
| Subtasks (add/remove) | Shipped |
| Search, filter, sort, stats | Shipped |
| JSON output (`--json`) | Shipped |
| Config file (`get`/`set`) | Shipped |
| Atomic writes | Shipped (hardening tracked in #37) |
| Result-based error handling | Shipped (extended in #59) |
| Unit and integration test suite | Shipped (extended in #79/#80) |
| CI on Ubuntu and Windows | Shipped (macOS tracked in #16) |
| Issue/PR templates, security policy, code of conduct | Shipped |

## How to claim an issue

1. Pick an open issue and comment with your plan (for example, "I'd like to work on this").
2. A maintainer assigns it to you to avoid duplicate work.
3. Create a branch: `git checkout -b <type>/<short-description>`.
4. Implement the change and add tests.
5. Run `cargo fmt`, `cargo clippy --all-targets`, and `cargo test`.
6. Open a PR that references the issue (`Closes #<number>`).

## Opening a new issue

Use the templates in `.github/ISSUE_TEMPLATE/` and apply at least one label
from each group: experience level, type, and priority. Untagged issues are
labeled `triage`.

## Backlog round 2 (contributor tracks)

These issues deepen the beginner-to-advanced path. Each is assigned to a live
milestone and carries experience, type, area, and priority labels.

### v0.7.0 - Contributor Experience

| Issue | Title | Level |
|---|---|---|
| #90 | Add alias coverage tests for ls, rm, do, and undo | beginner |
| #91 | Add regression tests for --no-color and NO_COLOR | beginner |
| #92 | Add edge-case tests for list --limit | beginner |
| #93 | Add ordering tests for list --reverse | beginner |
| #94 | Add a config list command | beginner |
| #95 | Add tasky version --json build metadata | beginner |
| #96 | Add --no-header for table output | beginner |
| #97 | Add README badges and a 60-second quickstart | beginner |
| #98 | Add tasky add --dry-run preview | beginner |
| #99 | Add tasky done --all with confirmation | beginner |
| #100 | Add tests for config key validation and defaults | beginner |
| #101 | Add sort-criterion validation error tests | beginner |
| #102 | Add a tasky tips command with examples | beginner |
| #103 | Add contributor onboarding checklist to CONTRIBUTING | beginner |

### v0.8.0 - Sync and TUI

| Issue | Title | Level |
|---|---|---|
| #104 | Add pagination to list with --page and --page-size | intermediate |
| #105 | Add list --priority filter | intermediate |
| #106 | Add due-date filters: --overdue, --due-today, --due-before, --due-after | intermediate |
| #107 | Add tasky log audit trail | intermediate |
| #108 | Add tasky backup and tasky restore | intermediate |
| #109 | Make file-lock timeout and retry configurable | intermediate |
| #110 | Add import conflict strategies (skip, merge, replace) | intermediate |
| #111 | Add RFC 4180 CSV export quoting tests | intermediate |
| #112 | Add search --field scoping | intermediate |
| #113 | Add date ranges to stats (--since, --until) | intermediate |
| #114 | Add configuration profiles with --profile | intermediate |
| #115 | Add XDG base-directory support | intermediate |
| #116 | Add JSON logging mode via tasky --log-format json | intermediate |
| #117 | Add terminal-width-aware table wrapping | intermediate |
| #118 | Add tasky doctor --fix safe repairs | intermediate |
| #119 | Add tasky review --since | intermediate |
| #120 | Add regex search with a linear-time guard | intermediate |
| #121 | Add tests for Unicode width and truncation | intermediate |

### v1.0.0 - Enterprise

| Issue | Title | Level |
|---|---|---|
| #122 | Add a CRDT-based multi-device sync engine | advanced |
| #123 | Add OAuth device-flow transport for sync | advanced |
| #124 | Add zero-knowledge encryption for sync payloads | advanced |
| #125 | Add a plugin capability model with signing | advanced |
| #126 | Add a tamper-evident audit log with hash chaining | advanced |
| #127 | Add OpenTelemetry traces and metrics | advanced |
| #128 | Add streaming export for large task sets | advanced |
| #129 | Add multi-user server mode with RBAC | advanced |
| #130 | Add an MCP server for AI agents | advanced |
| #131 | Add packaging for Homebrew, Scoop, AUR, Docker, and Nix | advanced |
| #132 | Add SLSA provenance and reproducible builds | advanced |
| #133 | Add an accessibility audit and high-contrast output | advanced |
| #134 | Add ICS calendar import and export | advanced |
| #135 | Add natural-language due-date parsing | advanced |

### Live filters

- Beginner: <https://github.com/MrGranday/tasky-cli/issues?q=is%3Aissue+is%3Aopen+label%3Abeginner>
- Intermediate: <https://github.com/MrGranday/tasky-cli/issues?q=is%3Aissue+is%3Aopen+label%3Aintermediate>
- Advanced: <https://github.com/MrGranday/tasky-cli/issues?q=is%3Aissue+is%3Aopen+label%3Aadvanced>
- Good first issue: <https://github.com/MrGranday/tasky-cli/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22>
- Help wanted: <https://github.com/MrGranday/tasky-cli/issues?q=is%3Aissue+is%3Aopen+label%3A%22help+wanted%22>
