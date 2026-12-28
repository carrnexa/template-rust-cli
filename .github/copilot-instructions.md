# Copilot Instructions

## Project Context

- This is a Cargo workspace. `crates/app-name-core` holds pure logic with no I/O, `crates/app-name-cli` holds the `app` binary, and `xtask` holds repository automation. Crate directories are named after the crates they contain.
- Run `cargo xtask check` before considering a change done. It runs formatting, clippy, tests, and docs exactly as CI does.
- Record user-facing changes with `cargo xtask changelog append <category> '<entry>'`. See [release-process.md](../docs/release-process.md) for the categories and entry style.
- Rust conventions live in [rust.instructions.md](instructions/rust.instructions.md).
- Commit message conventions live in [commit-instructions.md](commit-instructions.md).

## Documentation

- Do not hard-wrap Markdown. Write each paragraph or list item as one line.
