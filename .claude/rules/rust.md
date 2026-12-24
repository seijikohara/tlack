---
paths:
  - "src-tauri/**/*.rs"
  - "src-tauri/Cargo.toml"
---

# Rust

## Language and toolchain

- Use the toolchain pinned in `rust-toolchain.toml` and the 2024 edition.
- Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) and the latest official documentation of each crate. Read the documentation of the version in `Cargo.lock` before using an API.

## Lints

- `Cargo.toml` enables `clippy::all`, `clippy::pedantic`, and `clippy::nursery`, and denies `unsafe_code`. CI runs `cargo clippy --all-targets -- -D warnings`.
- The only unsafe code is `with_ns_window` in `toolbar.rs`, which turns the `NSWindow` pointer from Tauri into a reference. It carries `#[expect(unsafe_code, reason = "...")]` and a `// SAFETY:` comment. Do not add other unsafe code.
- Fix the cause of a warning. Do not use `#[allow(...)]`.
- Use `#[expect(lint, reason = "...")]` only when the lint is wrong for the case, for example `clippy::needless_pass_by_value` on a Tauri command, whose arguments are always owned. Write the reason as a complete sentence.
- Items of private modules are `pub(crate)` (`unreachable_pub`). `clippy::redundant_pub_crate` is disabled because it contradicts that lint.

## Errors

- Return `crate::error::Result`. Add a variant to `crate::error::Error` instead of converting errors to strings.
- Do not use `unwrap`, `expect`, or `panic!` outside tests. The only exception is `run()`, which has nothing to report a startup failure to.
- Log a failure with `log::warn!` when the caller cannot do anything about it, such as a failed badge update. Never log message contents, titles, or URLs of the Slack page beyond the scheme.

## Structure

- Keep decisions in pure functions (`navigation`, `title`, `permissions`, `zoom`) and keep the code that touches Tauri thin. Pure functions are unit tested; Tauri glue is verified manually.
- Name every meaningful value as a constant: URLs, labels, sizes, limits, identifiers, and shortcut keys.
- Mirror values shared with the injected script in both languages and say so in both doc comments: `NOTIFICATION_CLICK_FUNCTION`, `CONFIG_GLOBAL`, and `MAX_TRACKED_NOTIFICATIONS`.
- Write doc comments for every item. State what the item does and why, not how.
