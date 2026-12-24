# Git

- Write commit messages in Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`, `refactor:`, `build:`, `ci:`, `chore:`).
- Name branches `<type>/<topic>` in ASCII kebab-case, for example `feat/download-progress`.
- Review `git diff --staged` before every commit. Never commit `dist/`, `src-tauri/target/`, `src-tauri/gen/schemas/`, or signing keys.
- Run every check in the CI workflow before pushing: `bun run fmt:check`, `bun run check`, `bun test`, `bun run build`, and in `src-tauri` `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `cargo deny check`.
- Release by pushing a `v<version>` tag that matches the version in `src-tauri/Cargo.toml`; see `docs/release.md`.
