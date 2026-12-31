# Contribute to Tlack

This document is for developers who want to change Tlack.
You need experience with Rust or TypeScript.

## Build from source

You need these tools:

- [Bun](https://bun.sh/) 1.4.5 or later
- [rustup](https://rustup.rs). `rust-toolchain.toml` selects the Rust version.
- The [prerequisites of Tauri](https://v2.tauri.app/start/prerequisites/) for your system

Run these commands in the root of the repository:

```sh
bun install
bun run build      # Builds the injected script, which cargo needs
bun tauri dev      # Runs Tlack
```

To build an app bundle on macOS, run this command:

```sh
bun tauri build --debug --bundles app -c '{"bundle":{"createUpdaterArtifacts":false}}'
```

The result is `src-tauri/target/debug/bundle/macos/Tlack.app`.
The option `-c` turns off the packages for the updater, because they need the [signing key](docs/release.md#signing-key).

## Check a change

Run the same checks as the CI workflow before you push:

```sh
bun run fmt:check && bun run check && bun test && bun run build
cd src-tauri
cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test && cargo deny check
```

The tests cannot start the real app, because WebDriver does not support macOS.
For a change that affects the window or the Slack page, follow the [manual verification](docs/architecture.md#manual-verification).

## Source code

| Path                             | Content                                                                             |
| -------------------------------- | ----------------------------------------------------------------------------------- |
| `src/`                           | The TypeScript that Tlack injects into the Slack page                               |
| `src-tauri/`                     | The Rust app: windows, menu, notifications, links, downloads, settings, and updates |
| `script/version.ts`              | Selects the version of a release or a nightly build                                 |
| `script/third-party-licenses.ts` | Collects the licenses of the dependencies for the packages                          |
| `script/updater-manifest.ts`     | Creates `latest.json`, which installed copies read to find an update                |
| `.github/workflows/ci.yml`       | Checks each pull request and each commit on `develop`                               |
| `.github/workflows/build.yml`    | Builds the packages for the next two workflows                                      |
| `.github/workflows/nightly.yml`  | Replaces the nightly build                                                          |
| `.github/workflows/release.yml`  | Publishes a release                                                                 |

The [architecture](docs/architecture.md) explains the modules, the security model, and the details that depend on Slack.

## Branches

| Branch    | Content                                       | A new commit publishes                                    |
| --------- | --------------------------------------------- | --------------------------------------------------------- |
| `develop` | The latest state. This is the default branch. | The prerelease `nightly`, which replaces the previous one |
| `main`    | The released state                            | A release with a new tag                                  |

To submit a change:

1. Create a branch from `develop`.
2. Use [Conventional Commits](https://www.conventionalcommits.org) for the commit messages.
3. Open a pull request to `develop`.
4. Merge the pull request with **Squash and merge** or **Rebase and merge** after the check `CI` succeeds.

## Publish a release

1. Test the nightly build with the [manual verification](docs/architecture.md#manual-verification).
2. Open a pull request from `develop` to `main`:

   ```sh
   gh pr create --base main --head develop --title "Release" --body ""
   ```

3. Merge the pull request with **Create a merge commit** after the check `CI` succeeds.

The release workflow then builds the packages, creates the tag, and publishes the release.
Installed copies of Tlack offer the update at the next start.

- **Format of the tag:** `vYYYY.MM.DD-N`, for example `v2027.01.05-1`.
- **Date:** The date in Japan at the start of the workflow.
- **Number:** `N` counts the releases of the date and starts at 1.

[Releases and updates](docs/release.md) explains the details.

The [Homebrew tap](https://github.com/seijikohara/homebrew-tap) looks for a new release once a day.
To update the cask immediately, run `gh workflow run update.yml --repo seijikohara/homebrew-tap`.

If the release workflow fails, no release appears.
Correct the cause, and run `gh workflow run release.yml --ref main`.
If a workflow file on `develop` has changed in the meantime, merge `develop` into `main` instead. GitHub rejects a release whose workflow files differ from the default branch.

If a build of the nightly workflow fails, the previous nightly build stays available.
If the publication fails, some packages can be missing. Run the workflow again.

## Protected branches and tags

[Rulesets](https://github.com/seijikohara/tlack/rules) protect the branches and the release tags.
They apply to everyone, including administrators.

| Ruleset        | Target    | Rules                                                                                                 |
| -------------- | --------- | ----------------------------------------------------------------------------------------------------- |
| `develop`      | `develop` | No deletion and no force push. Changes need a pull request, a successful check, and a linear history. |
| `main`         | `main`    | No deletion and no force push. Changes need a pull request, a successful check, and a merge commit.   |
| `release tags` | `v*`      | A tag cannot move, and nobody can delete it.                                                          |

The tag `nightly` has no protection, because it moves with each nightly build.
