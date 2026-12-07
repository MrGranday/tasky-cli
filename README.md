# Tasky CLI

<p align="center">
  <b>An advanced, production-grade to-do list manager written in Rust</b>
</p>

<p align="center">
  <a href="https://github.com/MrGranday/tasky-cli/actions/workflows/rust.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/MrGranday/tasky-cli/rust.yml?branch=main&label=CI&style=for-the-badge&logo=github-actions" alt="CI" />
  </a>
  <a href="https://crates.io/crates/tasky-cli">
    <img src="https://img.shields.io/crates/v/tasky-cli?style=for-the-badge&logo=rust" alt="Crates.io" />
  </a>
  <a href="https://crates.io/crates/tasky-cli">
    <img src="https://img.shields.io/crates/d/tasky-cli?style=for-the-badge" alt="Downloads" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/license-MIT-blue?style=for-the-badge" alt="License" />
  </a>
  <a href="https://discord.gg/rust-lang">
    <img src="https://img.shields.io/discord/100000?style=for-the-badge&logo=discord" alt="Discord" />
  </a>
  <br />
  <a href="https://img.shields.io/badge/rust-1.85+-orange?style=for-the-badge&logo=rust" alt="Rust">
    <img src="https://img.shields.io/badge/rust-1.85+-orange?style=for-the-badge&logo=rust" />
  </a>
  <a href="https://github.com/MrGranday/tasky-cli/issues">
    <img src="https://img.shields.io/github/issues/MrGranday/tasky-cli?style=for-the-badge&logo=github" alt="Issues" />
  </a>
  <a href="https://github.com/MrGranday/tasky-cli/pulls">
    <img src="https://img.shields.io/github/issues-pr/MrGranday/tasky-cli?style=for-the-badge&logo=github" alt="PRs" />
  </a>
</p>

---

<p align="center">
  <b>Tasky</b> — manage your tasks without leaving the terminal. Built for Rust learners, maintained like enterprise software.
</p>

---

## ✨ Features

<table>
  <tr>
    <td width="50%"><b>📝 Add tasks</b> with priority, category, due date</td>
    <td width="50%"><b>🔍 Search</b> tasks by keyword</td>
  </tr>
  <tr>
    <td><b>✅ Done / Undone</b> tasks by ID</td>
    <td><b>📊 Filter & Sort</b> by status, priority, date, category</td>
  </tr>
  <tr>
    <td><b>🗂️ Subtasks</b> per task (add / remove)</td>
    <td><b>📦 JSON export</b> (`--json`) for scripting</td>
  </tr>
  <tr>
    <td><b>📈 Statistics</b> (`tasky stats`)</td>
    <td><b>⚙️ Config</b> (`tasky config get / set`)</td>
  </tr>
  <tr>
    <td><b>🧹 Clear</b> all or done-only tasks</td>
    <td><b>🎨 Colorized</b> output, overdue highlighting</td>
  </tr>
  <tr>
    <td><b>💾 Atomic writes</b> (temp + rename, no corruption)</td>
    <td><b>🖥️ Cross-platform</b> Windows CMD / PowerShell / Linux / macOS</td>
  </tr>
</table>

## 🚀 Quick Start

```bash
# Install
cargo install tasky-cli

# Add a task
tasky-cli add "Submit quarterly report" -p critical -c work -d 2026-12-15

# List pending high-priority tasks as JSON
tasky-cli list --pending --priority high --json

# Mark task 3 as done
tasky-cli done 3

# Add a subtask
tasky-cli subtask-add 2 "write unit tests"

# View statistics
tasky-cli stats

# Configure default priority
tasky-cli config set default_priority high
tasky-cli config get

# Update to the latest crates.io release
tasky-cli update
tasky-cli update --check
```

In the text table from `tasky-cli list`, category padding and task and subtask
truncation use terminal display cells. CJK characters can take two cells, and
truncation keeps combining marks and joined emoji with their grapheme cluster.
The full text is still available with `list --json`.

## 📦 Installation

### From crates.io (recommended)

```bash
cargo install tasky-cli
```

### From source

```bash
git clone https://github.com/MrGranday/tasky-cli.git
cd tasky
cargo build --release
cargo run -- add "Hello Tasky"
```

### Windows color support

```powershell
reg add HKCU\Console /v VirtualTerminalLevel /t REG_DWORD /d 1
```

## 🧱 Project Structure

```
src/
├── main.rs    # CLI entry point (clap subcommands)
├── lib.rs     # Public API exports
├── task.rs    # Domain model (Task, Priority, TaskyError, TaskyResult)
├── storage.rs # Persistence (atomic writes, config, load/save)
└── commands.rs # Business logic (every command returns TaskyResult)
tests/         # Integration tests (one file per command area)
```

## 🤝 Contributing

Tasky is a **beginner and intermediate** Rust project maintained to enterprise standards. Every issue carries labels for experience level, type, and priority.

> 🔴 **Red line:** Every pull request must include tests and pass `cargo test`, `cargo clippy --all-targets`, and `cargo fmt`. PRs without tests will not be merged.

### How to contribute

1. Pick an issue from the [Issues tab](https://github.com/MrGranday/tasky-cli/issues) — look for `good first issue`, `help wanted`, `beginner`, `intermediate`, or `advanced`.
2. Comment to claim it, then fork and branch: `git checkout -b feat/your-feature`
3. Implement, add tests, run `cargo test`, `cargo clippy`, `cargo fmt`.
4. Open a PR referencing the issue (e.g., "Closes #42").

New here? Start with the pinned [welcome issue #136](https://github.com/MrGranday/tasky-cli/issues/136)
and the full guide: [CONTRIBUTING.md](CONTRIBUTING.md).

Community and project documents:

- [Roadmap](ROADMAP.md) and [ISSUES.md](ISSUES.md) — what is next and how to
  pick work.
- [Governance](GOVERNANCE.md) — how decisions and responsibilities work.
- [Support](SUPPORT.md) — questions, bugs, features, and security reports.
- [Code of Conduct](CODE_OF_CONDUCT.md) — expected behavior.

### Issue labels

| Group | Labels |
|-------|--------|
| Experience | `beginner`, `intermediate`, `advanced`, `good first issue` |
| Type | `bug`, `enhancement`, `documentation`, `test`, `refactor`, `chore`, `performance`, `security` |
| Priority | `priority: low`, `priority: medium`, `priority: high`, `priority: critical` |
| Status | `help wanted`, `triage`, `epic` |
| Area | `cli`, `api`, `persistence`, `tui`, `release`, `dependencies`, `CI/CD`, `accessibility`, `observability`, `sync`, `plugin`, `audit`, `packaging`, `enterprise`, `dx`, `reliability`, `privacy`, `auth`, `sdk`, `ai`, `community` |

## 🛡️ Enterprise Standards

- **Result-based error handling** — no unchecked `unwrap()` on user input
- **Atomic file writes** — `tasks.json` never left half-written
- **CI matrix** — Ubuntu + Windows, clippy + fmt enforced
- **Semantic versioning** — releases via git tags, published to crates.io
- **Security policy** — see [SECURITY.md](SECURITY.md)
- **Code of Conduct** — see [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)
- **Governance and roadmap** — see [GOVERNANCE.md](GOVERNANCE.md) and [ROADMAP.md](ROADMAP.md)
- **Support policy** — see [SUPPORT.md](SUPPORT.md)

## 📄 License

MIT License — see [LICENSE](LICENSE).

---

<p align="center">
  Built with ❤️ and Rust by <a href="https://github.com/MrGranday">MrGranday</a> •
  <a href="https://github.com/MrGranday/tasky-cli/issues/new/choose">Open an issue</a> •
  <a href="https://github.com/MrGranday/tasky-cli/discussions">Discussions</a>
</p>
