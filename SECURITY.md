# Security Policy

## Supported Versions

| Version | Supported          |
|---------|--------------------|
| 0.4.x   | :white_check_mark: |
| < 0.4   | :x:                |

## Reporting a Vulnerability

Tasky CLI is a local, offline command-line tool. It does not make network requests, does not transmit data, and stores tasks in a local `tasks.json` file. The attack surface is minimal.

If you discover a security issue (e.g., arbitrary file write, path traversal, or denial of service via malformed input), please report it privately:

1. Open a [Security Advisory](https://github.com/MrGranday/tasky-cli/security/advisories/new) on GitHub, **or**
2. Email the maintainer directly.

Do **not** open a public issue for security vulnerabilities.

## Disclosure Process

1. The maintainer acknowledges receipt within 5 business days.
2. We investigate and confirm the issue.
3. A fix is developed and tested (`cargo test`, `cargo clippy`).
4. A patch release is published to crates.io and a GitHub release is tagged.
5. The advisory is published with credit to the reporter (unless they request anonymity).

## Scope

In scope:
- Local `tasks.json` file integrity
- CLI input validation and error handling
- Dependency security (via `cargo audit`)

Out of scope:
- Social engineering
- Physical access to the host machine
- Issues in the Rust toolchain or standard library
