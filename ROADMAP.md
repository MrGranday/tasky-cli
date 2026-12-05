# Roadmap

Tasky CLI ships in small, tested releases. The GitHub issue tracker is the
source of truth; this page is the friendly summary. See
[ISSUES.md](ISSUES.md) for the full contributor tracks and live filters.

## v0.7.0 - Contributor Experience

Theme: make the first contribution obvious, tested, and safe.

- Alias, color, limit, and reverse regression tests
- `config list`, `version --json`, `--no-header`, and `tips`
- `add --dry-run` and `done --all` with confirmation
- README badges and a 60-second quickstart
- Contributor onboarding checklist and clearer label taxonomy

## v0.8.0 - Sync and Larger Workflows

Theme: work across devices and larger task sets without losing data.

- Pagination, priority filters, and due-date filters
- Audit log, backup/restore, and configurable lock retries
- Import conflict strategies and CSV quoting tests
- Search field scoping, date ranges, profiles, and XDG paths
- JSON logging, terminal-width wrapping, and `doctor --fix`
- Pagination, regex search with a linear-time guard, and Unicode width tests

## v1.0.0 - Enterprise and Platform

Theme: multi-user, secure, and operationally boring.

- CRDT multi-device sync, OAuth transport, and zero-knowledge payloads
- Plugin capability model and a tamper-evident audit log
- OpenTelemetry traces and metrics
- Multi-user server mode with RBAC and an MCP server
- Packaging for Homebrew, Scoop, AUR, Docker, and Nix
- SLSA provenance, reproducible builds, and accessibility audit
- Calendar (ICS) integration and natural-language due dates

## How to help

Pick an issue matching your level, or open a design discussion for a roadmap
gap. Every PR needs tests; see [CONTRIBUTING.md](CONTRIBUTING.md).
