# CLI error message guide

Good command line errors tell the user what failed, why it matters, and what to try next.

## Structure

- Start with the action that failed in plain language.
- Name the invalid value, missing file, or conflicting option.
- Give one concrete recovery step or example command.
- Keep the main message short and put detail behind a verbose flag where suitable.

## Consistency

- Use the same terms as the help text for commands and flags.
- Return a non zero exit code for every failure.
- Write errors to standard error so scripts can separate output from diagnostics.
- Avoid exposing tokens, passwords, or full home directory paths in shared logs.

## Testing

Add a test for the exit code and the key part of the message for each new error path.
