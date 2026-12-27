# Troubleshooting

This guide covers common problems when building or running tasky-cli.
If your problem is not listed here, see [SUPPORT.md](./SUPPORT.md) for
how to ask for help.

## `cargo` is not found

Install Rust with rustup, then open a new terminal so the updated `PATH`
is picked up. Confirm the toolchain is available:

```bash
rustc --version
cargo --version
```

## The build fails with a compiler error

Update the toolchain and try a clean build before reporting the error:

```bash
rustup update stable
cargo clean
cargo build --release
```

If it still fails, copy the first error in full, including the file and
line numbers. Later errors are often caused by the first one.

## `tasky` is not found after installing

Check that Cargo binary directory, usually `~/.cargo/bin`, is on your
`PATH`. On Windows, also confirm you are running the command from a new
terminal after installation. You can always run the built binary directly
from `target/release` while sorting out your `PATH`.

## Tasks seem to be missing

Tasky stores data in a local file. If you run it from a different working
directory or as a different user, you may be looking at a different data
file. Check where your current build stores its data, and back the file up
before moving or editing it by hand.

## A command is rejected or does nothing

Run the command with `--help` to check the exact flags for your version,
for example `tasky add --help`. If a task identifier is rejected, list your
tasks first and copy the identifier exactly as shown.

## Colours or symbols look wrong in the terminal

Some terminals and fonts do not render every symbol or colour correctly.
Try a different terminal or font, and check whether your terminal is set
to a UTF-8 encoding. Include your terminal name and operating system in
any report about display problems.

## Still stuck?

Open an issue with your operating system, `rustc --version` output, the
exact command you ran, and the full error message. Remove any private
task details before posting.
