# Governance

Tasky CLI is an MIT-licensed open-source project. This document explains how
decisions are made and how contributors earn responsibility.

## Principles

1. **Tests are mandatory.** A behavior change without a test is not done.
2. **User data is sacred.** No silent data loss, no half-written files.
3. **Small, reviewable changes.** One issue and one focused PR at a time.
4. **Respectful collaboration.** The Code of Conduct applies everywhere.
5. **Honest documentation.** Document what works, what does not, and how to
   recover.

## Roles

| Role | Responsibilities |
|---|---|
| Contributor | Opens issues and PRs, writes tests, reviews when asked |
| Reviewer | Reviews PRs in an area, helps triage, mentors newcomers |
| Maintainer | Merges, manages releases and security reports, sets roadmap |

Current maintainers are listed on the repository profile and in release notes.

## Decision making

- **Routine changes** (bug fixes, docs, tests, small features): lazy
  consensus. A maintainer approves and CI passes.
- **Larger features or architecture**: open a design issue or ADR-style note
  first, then implement in slices.
- **Security fixes**: handled privately per [SECURITY.md](SECURITY.md).
- **Releases and roadmap**: maintainers decide in public issues.

## Becoming a reviewer or maintainer

Sustained, high-quality contributions and reviews are the path. A contributor
may be invited after multiple merged PRs that follow the standards and include
tests, thoughtful reviews, and reliable, respectful communication.

## Releases

- Semantic versioning; user-facing changes are recorded in `CHANGELOG.md`.
- Release tags are published to crates.io and GitHub Releases.
- Breaking changes are called out with a migration note.

## Changes to this document

Open a PR with the proposed change and rationale. Governance changes require
maintainer approval.
