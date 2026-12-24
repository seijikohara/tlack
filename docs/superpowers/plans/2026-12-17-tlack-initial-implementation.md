# tlack initial implementation plan

Design: [2026-12-17-tlack-design.md](../specs/2026-12-17-tlack-design.md)

Branch: `feat/initial-app` in the worktree `.claude/worktrees/initial-app`.

## Tasks

Each task ends with its checks passing and a commit.

1. **Scaffold**
   - `package.json` (Bun scripts), `bunfig.toml`, `tsconfig.json`, `.editorconfig`, `.gitignore`.
   - `src-tauri/`: `Cargo.toml` (edition 2024, `[lints]`), `rust-toolchain.toml`, `rustfmt.toml`,
     `build.rs` (`AppManifest::commands`), `tauri.conf.json`, `capabilities/slack-remote.json`,
     `Info.plist`, `Entitlements.plist`.
   - Original application icon (`app-icon.svg`) and the generated icon set (`tauri icon`).
2. **Rules**: `CLAUDE.md` and `.claude/rules/{rust,tauri,typescript,testing,git}.md`.
3. **Injected script** (test first): `config.ts`, `slack-dom.ts`, `ipc.ts`, `notification.ts`,
   `title-bar.ts`, `index.ts`, and their `*.test.ts` files.
4. **Rust pure modules** (test first): `slack.rs`, `navigation.rs`, `title.rs`, `user_agent.rs`,
   `zoom.rs`, `settings.rs`, `permissions.rs`, `inject.rs`, `error.rs`, the validation part of
   `notification.rs`.
5. **Rust wiring**: `window.rs`, `notification.rs` (sink and click handling), `download.rs`,
   `menu.rs`, `updater.rs`, `lib.rs`, `main.rs`.
6. **IPC integration tests**: `src-tauri/tests/ipc_acl.rs` with `tauri::test`.
7. **CI and release**: `.github/workflows/ci.yml`, `.github/workflows/release.yml`,
   `src-tauri/deny.toml`.
8. **Documentation**: `README.md`, `LICENSE`, `docs/architecture.md`, `docs/release.md`.
9. **Updater key**: generate the key pair outside the repository and set `plugins.updater.pubkey`.
10. **Verification**: automated checks, `bun tauri build --debug`, and on-device checks on macOS.

## Checks

| Area        | Commands                                                                                                 |
| ----------- | -------------------------------------------------------------------------------------------------------- |
| TypeScript  | `bun run fmt:check`, `bun run check`, `bun test`, `bun run build`                                        |
| Rust        | `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo deny check` |
| Application | `bun tauri build --debug`, then the on-device checklist in `docs/architecture.md`                        |

## Out of scope

The non-goals of the design. Pushing, opening a pull request, and creating repository secrets
require the maintainer's confirmation.
