# tlack

Tlack is a Slack desktop client built with Tauri 2. The main window loads the Slack web client from `https://app.slack.com/client`. An initialization script integrates the page with the desktop: native notifications, and on macOS a title bar that merges with the Slack top bar.

## Language

- Write every text in this repository in English technical writing: code, comments, documentation, commit messages, and pull requests.
- Write the application name that users see as `Tlack` (`APP_NAME` in `lib.rs`, `productName` in `tauri.conf.json`). Identifiers keep the lowercase `tlack`: the bundle identifier, crates, packages, the repository, file paths, and globals of the injected script.

## Commands

Run the commands from the repository root unless a working directory is given.

| Purpose                                            | Command                                                                                  |
| -------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| Install dependencies                               | `bun install`                                                                            |
| Build the injected script (`dist/tlack-inject.js`) | `bun run build`                                                                          |
| Format TypeScript, JSON, and Markdown              | `bun run fmt`                                                                            |
| Check formatting                                   | `bun run fmt:check`                                                                      |
| Type-check TypeScript                              | `bun run check`                                                                          |
| Test TypeScript                                    | `bun test`                                                                               |
| Audit npm dependencies                             | `bun audit`                                                                              |
| Run the application                                | `bun tauri dev`                                                                          |
| Format Rust (in `src-tauri`)                       | `cargo fmt --all`                                                                        |
| Lint Rust (in `src-tauri`)                         | `cargo clippy --all-targets -- -D warnings`                                              |
| Test Rust (in `src-tauri`)                         | `cargo test`                                                                             |
| Check Rust dependencies (in `src-tauri`)           | `cargo deny check`                                                                       |
| Build an unsigned debug application                | `bun tauri build --debug --bundles app -c '{"bundle":{"createUpdaterArtifacts":false}}'` |

- `cargo` needs `dist/tlack-inject.js`: run `bun run build` first. `build.rs` fails with a message when the file is missing.
- JavaScript tooling is Bun only. Do not add Biome, Prettier, ESLint, Vitest, or Jest.

## Architecture

- `src/` is the TypeScript that Rust injects into the Slack page. `bun build` bundles it into one IIFE in `dist/`, and `src-tauri/src/inject.rs` embeds the bundle with `include_str!`.
- `src-tauri/` is the Rust application. `lib.rs` registers the plugins, the command, and the main window.
- The Slack page is remote, untrusted content. Every script on `https://app.slack.com` can call the commands that the `slack-remote` capability grants, so the capability grants as little as possible. Badge, zoom, and updates run in Rust without IPC.
- Slack DOM selectors live in `src/slack-dom.ts`; Slack URLs and hosts live in `src-tauri/src/slack.rs`. Change Slack-specific details there only.
- `script/` contains the scripts of the build workflows. Write them in TypeScript for Bun, or in Bash when they only call other commands.

See [docs/architecture.md](docs/architecture.md) for the module map and the security model, and [docs/release.md](docs/release.md) for releases and updates.

## Branches

- `develop` is the default branch. Every push to it replaces the prerelease `nightly`.
- `main` is the released state. Every merge into `main` publishes a release with a tag such as `v2027.01.05-1`. `script/version.ts` selects the version.
- Rulesets require a pull request and the check `CI` for both branches.

## Documents

Keep the documents in sync with the behavior:

| File                                         | Audience                 |
| -------------------------------------------- | ------------------------ |
| [README.md](README.md)                       | People who install Tlack |
| [docs/guide.md](docs/guide.md)               | People who use Tlack     |
| [CONTRIBUTING.md](CONTRIBUTING.md)           | Developers               |
| [docs/architecture.md](docs/architecture.md) | Developers               |
| [docs/release.md](docs/release.md)           | Maintainers              |

## Rules

Path-scoped rules in `.claude/rules/`:

| File                                         | Scope                                                       |
| -------------------------------------------- | ----------------------------------------------------------- |
| [rust.md](.claude/rules/rust.md)             | Rust code in `src-tauri/`                                   |
| [tauri.md](.claude/rules/tauri.md)           | Capabilities, commands, plugins, windows, and configuration |
| [typescript.md](.claude/rules/typescript.md) | The injected script in `src/`                               |
| [testing.md](.claude/rules/testing.md)       | Tests in both languages and manual verification             |
| [git.md](.claude/rules/git.md)               | Commits, branches, and pull requests                        |
