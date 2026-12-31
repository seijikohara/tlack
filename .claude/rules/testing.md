---
paths:
  - "src/**/*.test.ts"
  - "src/test-setup.ts"
  - "script/**/*.ts"
  - "src-tauri/src/**/*.rs"
---

# Testing

## Layers

| Layer              | Tool                                                                 | Scope                                                                                                      |
| ------------------ | -------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| Rust unit tests    | `cargo test`                                                         | Pure functions: navigation and permission policies, title parsing, notification validation, settings, zoom |
| IPC access control | `tauri::test` on the mock runtime (`src-tauri/src/ipc_acl_tests.rs`) | Which origins and windows may call which commands, with the real capabilities                              |
| Injected script    | `bun test` with happy-dom (`src/test-setup.ts`)                      | DOM integration, the `Notification` replacement, IPC calls through `mockIPC`                               |
| Scripts            | `bun test` with files in temporary directories                       | The versions, the license notices, and the update manifest of the packages                                 |
| Application        | Manual, on macOS                                                     | Everything that needs a real webview and Slack; see the checklist in `docs/architecture.md`                |

## Rules

- Write the test first for every new behavior and every bug fix.
- Name a test after the behavior it checks: `other_origins_may_not_notify`, `"marks a top bar that Slack renders later"`.
- Arrange, act, and assert in that order, separated by blank lines.
- Prefer table-driven tests for policies.
- Inject what a test cannot control instead of mocking modules: the notification sink and the handler of `slack://` links in Rust, the element measurement in `title-bar.ts`.
- Keep line and function coverage of every TypeScript file at 90 % or more (`bunfig.toml`). `bun test` always measures coverage (`coverage = true`), so a file below the threshold fails the run locally as in CI.
- WebDriver does not support macOS, so there are no end-to-end tests. Verify the application manually before a release.
