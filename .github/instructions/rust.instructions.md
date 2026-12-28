---
description: "Rust style for CarrNexa projects: pure logic separated from I/O, file item order, explicit control flow with guard clauses, named intermediates, typed errors, and documented invariants. Use when writing or editing Rust code."
applyTo: "**/*.rs"
---
# Rust Style

## Structure

- Library crates hold pure logic with no terminal, file, network, or process I/O. Binary crates own I/O, argument parsing, and exit codes.
- Keep modules small and focused on one concept. Prefer small types and helpers that reduce how much state a reader has to hold in their head.
- Keep items private by default. Mark an item `pub` only when another crate needs it, and use `pub(crate)` when only other modules in the same crate do. When code becomes needed elsewhere, first decide where it belongs. If it already sits in the module that owns its concept, widen its visibility only as far as the new use needs. If it sits somewhere that only happened to use it first, move it to where the concept belongs.
- Prefer a separate focused function over generalizing an existing one with extra parameters or flags so it can serve two different uses.

## File Order

Order a file's items by these sections, from top to bottom. Leave out any section the file doesn't need.

1. Module doc comment (`//!`)
2. `mod` declarations
3. `use` imports: the standard library, then third-party crates, then this crate, each group separated by a blank line
4. Constants and statics, except those whose type is defined in this file, which follow that type
5. Types, each followed by its inherent `impl` and then its trait impls
6. Free functions, private helpers before the functions that use them
7. `main`, in binary crates
8. The `#[cfg(test)] mod tests` block

Within each section, define helpers before the code that uses them where the order allows, so a file reads top-down. Types that describe a hierarchy, such as clap command and argument types, read from the root down instead.

Keeping each type next to its `impl` blocks takes priority over defining helpers first. A free function called from an `impl` is therefore defined further down the file, so an unfamiliar call inside an `impl` is usually a local helper below it, not an import.

## Control Flow

Code should read top to bottom and state exactly what it does.

- Use guard clauses and early returns for invalid or no-op cases instead of nesting the main path inside `if`/`else`. Use `let ... else` when the guard also binds a value, and `?` to return errors from fallible calls.
- An `if` expression is the idiomatic way to choose between two values, and rustfmt always splits it across lines. Keep both arms to simple values. Use `match` for more than two outcomes, and move longer decisions into a small helper with early returns.
- Prefer iterator chains (`iter`, `filter`, `map`, `collect`) over index loops for transforming collections, with one short, single-purpose closure per step. Use a `for` loop when the body has side effects, early exits, or logic longer than a line or two. Do not nest closures.
- Use `match`, `if let`, or `let ... else` instead of `Option` and `Result` combinators that place the fallback before the main case, such as `map_or` and `map_or_else`. Simple combinators such as `map`, `ok_or`, and `unwrap_or_default` are fine.
- Avoid nested calls inside arguments, `return`, or macros. Give intermediate results descriptive names on their own lines. A single constructor or call with simple arguments is fine inline, as is a builder chain that rustfmt splits one call per line.
- Split long compound boolean conditions into separate guards or named booleans.
- Check state explicitly with methods such as `is_empty()` and `is_none()`.

## Layout

- Use blank lines to group statements that belong to the same concept. This is a judgment call, not a fixed rule. Small, simple functions can stay dense. In longer functions, end a group after a finished block (`for`, `while`, `match`, or an `if` body) before the next statement, and keep a `let` next to the guard that checks it. When a longer group needs internal structure but still belongs together, label its sub-steps with short comments instead of splitting it apart.
- Separate the final expression or `return` from the code before it with a blank line, unless it returns a binding created on the line directly above.
- Put a blank line before a comment that labels a group, unless it is the first line of a block. A comment that explains a single line stays directly above that line, attached to its group.
- Use trailing comments for dense, parallel lines such as config tables, or for a line that already sits under a group label. Otherwise, put the comment on its own line above the code.

## Naming

- Use modifier-then-noun names: `source_id`, `raw_id`, `target_index`.
- Include the unit in the name when a value has one: `timeout_ms`, `span_bytes`.

## Errors and Invariants

- Library crates return typed errors defined with `thiserror`. Do not use `anyhow` or `Box<dyn Error>` in library crates.
- Outside tests, use `expect("...")` instead of `unwrap()`, with a message that states the invariant that makes the call safe.
- Validate the same way in debug and release builds. Never truncate or coerce silently; use `try_from` and handle the failure. A check on a profiled hot path may become `debug_assert!` only with a comment explaining why.
- Encode invariants in types where practical, such as newtypes, `NonZero*` integers, and enums instead of loose flags. Use compile-time assertions (`const _: () = assert!(...);`) for size and layout requirements.
- Every `unsafe` block has a `// SAFETY:` comment explaining why it is sound.

## Documentation

- Every public item has a doc comment: a one-line summary, then paragraphs split by concept. Add `# Errors`, `# Panics`, and `# Safety` sections where they apply.
- Doc comments describe contracts and invariants, not implementation steps.
- Wrap doc comments and regular comments at 100 columns, since rustfmt only wraps code. A summary may continue onto a second line, because rustdoc and clap treat the whole first paragraph as the summary. Text that cannot break cleanly, such as string literals, URLs, and TOML strings, may run past the limit.
- Inline comments explain why, not what. Single-sentence comments start with a capital letter and have no trailing period.

## Testing

- Unit tests live next to the code in `#[cfg(test)] mod tests`. Binary behavior is tested in `tests/` by running the compiled binary.
- Name tests after the behavior they verify, such as `run_example_fails_when_requested`.
- Test invariants and edge cases rather than restating the implementation.
- Use `#[should_panic(expected = "...")]` for documented panics.

## Lints

- Code must pass `cargo xtask check`.
- Do not silence a lint without a reason. Use `#[expect(lint_name, reason = "...")]` rather than `#[allow(...)]`, so the compiler flags the exception once it is no longer needed.
