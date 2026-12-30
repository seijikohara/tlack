# Git

- Write commit messages in Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`, `refactor:`, `build:`, `ci:`, `chore:`).
- Name branches `<type>/<topic>` in ASCII kebab-case, for example `feat/download-progress`.
- Review `git diff --staged` before every commit. Never commit `dist/`, `src-tauri/target/`, `src-tauri/gen/schemas/`, or signing keys.
- Run every check in the CI workflow before pushing: `bun run fmt:check`, `bun run check`, `bun test`, `bun run build`, and in `src-tauri` `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `cargo deny check`.
- Create branches from `develop`, and open pull requests to `develop`. Merge them with squash or rebase.
- Release with a pull request from `develop` to `main`, merged with a merge commit. The release workflow creates the tag, such as `v2027.01.05-1`; do not push a release tag by hand. See `CONTRIBUTING.md`.
