# Frequently asked questions

## What is Tasky CLI?

Tasky CLI is a simple to-do list application for the command line, written in Rust. It is intended for managing tasks from a terminal without needing a separate graphical interface.

## How do I see the available commands?

Start with the usage instructions in the README and the built in help for the version you installed. Command names and options can change between releases, so the help output for your build is the most reliable reference.

## Where are my tasks stored?

Check the README for the storage file and location used by your version before moving or backing up your data. If you report a storage problem, mention your operating system and whether the file exists, but do not share private task contents.

## What should I check if a task does not appear?

Confirm that you are running the same build and working directory, then list your tasks again. If the task is still missing, note the exact command you ran and any error message before opening an issue.

## How do I report a bug?

Search the existing issues first. Include your Tasky CLI version or commit, operating system, Rust version if you built from source, the command you ran, what you expected and what happened instead.

## How can I contribute?

Read `CONTRIBUTING.md` and `CODE_OF_CONDUCT.md` before opening a pull request. Keep each change focused and add or update tests in the `tests` directory where behaviour changes.
