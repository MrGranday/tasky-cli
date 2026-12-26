# Contributing to Tasky

Thank you for your interest in contributing to **Tasky CLI**, an advanced, production-grade to-do list manager written in Rust. Tasky is designed to serve both beginner and intermediate contributors, with a clear progression path from simple documentation fixes to advanced domain modeling, error handling, and performance work.

This document governs how contributions are made, reviewed, and merged. By contributing, you agree to follow these guidelines.

---

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [How to Contribute](#how-to-contribute)
- [Issue Labels and Triage](#issue-labels-and-triage)
- [Pull Request Process](#pull-request-process)
- [Code Review Policy](#code-review-policy)
- [Code Style and Standards](#code-style-and-standards)
- [Testing Requirements](#testing-requirements)
- [Commit Message Convention](#commit-message-convention)
- [Releases and Versioning](#releases-and-versioning)
- [Community and Support](#community-and-support)
- [License](#license)

---

## Code of Conduct

We are committed to fostering a welcoming and inclusive community. Please read and abide by our [Code of Conduct](CODE_OF_CONDUCT.md). Harassment, discrimination, or disruptive behavior will not be tolerated.

---

## Getting Started

### Prerequisites

- **Rust** (stable toolchain, 1.85 or later): https://rust-lang.org/tools/install
- **Git**: https://git-scm.com/
- **Editor**: VS Code with `rust-analyzer` is recommended

### Build and Test Locally

```bash
# Clone the repository
git clone https://github.com/MrGranday/tasky-cli.git
cd tasky

# Build
cargo build

# Run the full test suite
cargo test

# Run clippy lints
cargo clippy --all-targets

# Format code
cargo fmt
```

> **Red line:** All contributions must pass `cargo test`, `cargo clippy --all-targets`, and `cargo fmt` before review. Pull requests that fail these checks will not be merged.

---

## How to Contribute

### 1. Find an Issue

Browse the [Issues](https://github.com/MrGranday/tasky-cli/issues) tab. Issues are tagged with labels indicating experience level and type:


## Contributor onboarding checklist

New here? Work through this list in order. It links to the detailed sections above rather than repeating them.

### Your first day

- [ ] Read the [Code of Conduct](CODE_OF_CONDUCT.md).
- [ ] Fork the repository and clone your fork.
- [ ] Build the project and run the test suite once, before changing anything, so you know what a clean run looks like. See [Getting Started](#getting-started) and [Testing Requirements](#testing-requirements).
- [ ] Try the CLI yourself: add a task, list it, complete it, and delete it.
- [ ] Browse the live issue lists: [good first issues](https://github.com/MrGranday/tasky-cli/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22), [beginner issues](https://github.com/MrGranday/tasky-cli/issues?q=is%3Aissue+is%3Aopen+label%3Abeginner), and [unassigned issues](https://github.com/MrGranday/tasky-cli/issues?q=is%3Aissue+is%3Aopen+no%3Aassignee).
- [ ] Comment on the issue you want, saying you are claiming it and how you plan to approach it. Wait for a maintainer to confirm before starting large changes.

### Your first pull request

- [ ] Create a branch from `main` in your fork, named for the change, for example `docs/onboarding-checklist-103` or `fix/task-list-ordering`.
- [ ] Make the smallest change that solves the issue. Keep unrelated cleanups for a separate pull request.
- [ ] Add or update tests for any behaviour change.
- [ ] Run the full test suite and the formatting and lint checks described in [Code Style and Standards](#code-style-and-standards). Paste the real results into the pull request, including failures.
- [ ] Write commits following the [Commit Message Convention](#commit-message-convention).
- [ ] Open the pull request against `main`, link the issue it closes, and fill in every section of the template.
- [ ] Respond to review comments by pushing new commits to the same branch. Do not open a second pull request for the same change.

### Your first week

- [ ] Review another contributor's pull request. Reviewing is a contribution, and it teaches you the codebase faster than reading it.
- [ ] Pick a second issue one level up: [intermediate issues](https://github.com/MrGranday/tasky-cli/issues?q=is%3Aissue+is%3Aopen+label%3Aintermediate) once a beginner issue has merged.
- [ ] Read [ISSUES.md](ISSUES.md) and [ROADMAP.md](ROADMAP.md) to see where the project is heading before proposing larger work.
- [ ] If you get stuck, ask in the issue thread with what you tried and the exact error. See [Community and Support](#community-and-support).

| Label | Meaning |
|-------|---------|
| `good first issue` | Beginner-friendly; ideal for first-time contributors |
| `beginner` | Basic Rust, simple CLI or docs work |
| `intermediate` | Requires structs, Result handling, file I/O, testing |
| `advanced` | Complex domain modeling, performance, architecture |
| `bug` | Something is broken |
| `enhancement` | New feature or improvement |
| `documentation` | Docs-only change |

Comment on an issue to claim it (e.g., "I'd like to work on this"). A maintainer will assign it to you.

### 2. Fork and Branch

```bash
# Fork on GitHub, then clone your fork
git clone https://github.com/YOUR_USERNAME/tasky.git
cd tasky

# Create a descriptive branch
git checkout -b feat/add-subtask-support
# or: git checkout -b fix/remove-index-panic
```

Branch naming convention: `<type>/<short-description>` where `type` is `feat`, `fix`, `docs`, `test`, `refactor`, `chore`, or `security`.

### 3. Make Changes

- Keep changes small and focused (one feature or bug fix per PR).
- Follow the [Code Style and Standards](#code-style-and-standards).
- Add or update tests for every change.
- Update documentation (`README.md`, `CONTRIBUTING.md`) when user-facing behavior changes.
- Ensure every issue you close has a corresponding test case (red line rule).

### 4. Commit

Use [Conventional Commits](https://www.conventionalcommits.org/):

```bash
git commit -m "feat: add subtask add/remove commands"
git commit -m "fix: validate due date before persisting"
git commit -m "docs: update contributing guide with PR template"
git commit -m "test: add integration tests for filter command"
```

### 5. Submit a Pull Request

1. Push your branch: `git push origin feat/add-subtask-support`
2. Open a pull request against `main`.
3. Use the PR template. Link the issue you're addressing (e.g., "Closes #42").
4. Ensure CI passes (build, clippy, tests on Ubuntu and Windows).

### 6. Respond to Review

Maintainers will review your PR. Address all review comments, push updates, and re-request review. Do not force-push after review has started unless asked.

---

## Issue Labels and Triage

Every issue **must** be tagged. Untagged issues will be labeled `triage` and may be closed if not addressed within 14 days.

### Experience Level Labels

- `beginner` — New to Rust/open source; small, well-scoped tasks
- `intermediate` — Comfortable with Rust ownership, `Result`, modules, and tests
- `advanced` — Complex architecture, unsafe code, performance, API design

### Type Labels

- `bug` — Incorrect behavior or crash
- `enhancement` — New capability
- `documentation` — Docs only
- `test` — Test coverage additions
- `performance` — Speed or memory improvements
- `security` — Vulnerability or security hardening

### Priority Labels

- `priority: low`, `priority: medium`, `priority: high`, `priority: critical`

---

## Pull Request Process

### Checklist

Before submitting, ensure:

- [ ] Branch is up to date with `main`
- [ ] `cargo fmt` applied
- [ ] `cargo clippy --all-targets` clean (no new warnings)
- [ ] `cargo test` passes
- [ ] At least one test added or updated for the change
- [ ] Documentation updated if user-facing
- [ ] PR references the issue (e.g., "Closes #12")
- [ ] Commit messages follow Conventional Commits

### Review Criteria

Reviewers evaluate:

1. Correctness — does it solve the issue without regressions?
2. Safety — proper `Result` handling, no unchecked `unwrap()` on user input
3. Idiomatic Rust — ownership, error propagation, avoid unnecessary cloning
4. Tests — coverage of happy path and error cases
5. Documentation — README/CONTRIBUTING updated as needed

### Merge Requirements

- At least one maintainer approval
- All CI checks passing
- No merge conflicts
- Linked issue resolved or referenced

---

## Code Review Policy

- Reviews are constructive and respectful.
- Authors respond to review comments within 7 days; stale PRs may be closed.
- Maintainers have final say on merge decisions.
- Security-related PRs require two maintainer approvals.

---

## Code Style and Standards

### Rust

- Run `cargo fmt` before committing (default Rust style).
- Run `cargo clippy --all-targets`; address all warnings.
- Prefer `Result` propagation (`?`) over `unwrap()`/`expect()` on user-facing paths.
- Use `TaskyResult<T>` and `TaskyError` from `tasky_cli::task` for domain errors.
- Avoid cloning large structures where borrowing suffices.
- Document all public items with `///` doc comments.

### File Layout

```
src/
  main.rs        # CLI entry point (clap subcommands)
  lib.rs         # Public exports
  task.rs        # Domain model (Task, Priority, TaskyError, TaskyResult)
  storage.rs     # Persistence (atomic writes, config, load/save)
  commands.rs    # Business logic (all commands return TaskyResult)
tests/
  *.rs           # Integration tests (one file per command area)
```

---

## Testing Requirements

**Every change must include tests.** This is non-negotiable (the "red line" rule).

- **Unit tests** live alongside the code in `#[cfg(test)] mod tests`.
- **Integration tests** live in `tests/` and exercise commands end-to-end against temp JSON files.
- Test happy paths, error paths (invalid IDs, empty text, bad dates), and edge cases.
- Clean up temp files after each test.
- Use deterministic temp file names to avoid parallel test conflicts.

Run tests with:

```bash
cargo test
```

---

## Commit Message Convention

Tasky uses [Conventional Commits](https://www.conventionalcommits.org/). Format:

```
<type>[optional scope]: <description>
```

Types:

- `feat` — new feature
- `fix` — bug fix
- `docs` — documentation only
- `test` — adding or correcting tests
- `refactor` — code change that neither fixes a bug nor adds a feature
- `perf` — performance improvement
- `chore` — build/tooling/maintenance
- `security` — security fix

Examples:

```
feat: add subtask add/remove commands
fix(cli): validate due date format before persisting
docs: update contributing guide with PR template
test(commands): add integration tests for filter command
```

---

## Releases and Versioning

Tasky follows [Semantic Versioning](https://semver.org/) (`MAJOR.MINOR.PATCH`).

- Releases are triggered by pushing a `v*.*.*` tag.
- GitHub Actions builds, tests, and publishes to crates.io on tag push.
- Changelog entries are added to `CHANGELOG.md` (keep a `Unreleased` section).

---

## Community and Support

- **Questions:** [GitHub Discussions](https://github.com/MrGranday/tasky-cli/discussions)
- **Bugs/Features:** [GitHub Issues](https://github.com/MrGranday/tasky-cli/issues)
- **Rust Community:** [Rust Discord](https://discord.gg/rust-lang), [r/rust](https://reddit.com/r/rust/)
- **Social:** Share progress with `#rustlang` or `#tasky`

No question is too small. Maintainers review issues and PRs regularly.

---

## License

By contributing to Tasky, you agree to license your contributions under the [MIT License](LICENSE).

---

## Appendix: Red Line Rules

1. **Tests required:** Every feature or bug fix must include a test case.
2. **CI green:** `cargo test`, `cargo clippy --all-targets`, and `cargo fmt` must pass.
3. **Issue-linked:** Every PR must reference the issue it resolves.
4. **No unchecked unwraps:** User input must be handled via `Result`, not `unwrap()`/`expect()`.
5. **Documentation updated:** User-facing changes require README/CONTRIBUTING updates.
