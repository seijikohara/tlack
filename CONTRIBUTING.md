# Contribute to Tlack

The document is for developers who want to change Tlack. You need experience with Rust or TypeScript.

- **App:** Tlack is a desktop app, written in Rust with [Tauri 2](https://v2.tauri.app/).
- **Page:** The main window shows the web client of Slack in the webview of the system.
- **Injected script:** Tauri adds a TypeScript bundle to the Slack page. The bundle connects the page with the notifications and the title bar of the system.

## Build from source

You need three tools:

- [Bun](https://bun.sh/) 1.4.5 or later
- [rustup](https://rustup.rs). `rust-toolchain.toml` selects the Rust version.
- The [prerequisites of Tauri](https://v2.tauri.app/start/prerequisites/) for your system

Run the commands in the root of the repository:

| Task                                           | Command                                                                                  |
| ---------------------------------------------- | ---------------------------------------------------------------------------------------- |
| Install the dependencies                       | `bun install`                                                                            |
| Build the injected script, which `cargo` needs | `bun run build`                                                                          |
| Run Tlack                                      | `bun tauri dev`                                                                          |
| Build an app bundle on macOS                   | `bun tauri build --debug --bundles app -c '{"bundle":{"createUpdaterArtifacts":false}}'` |

- **Result:** The app bundle is `src-tauri/target/debug/bundle/macos/Tlack.app`.
- **Option `-c`:** The option turns off the packages for the updater, because the packages need the [signing key](docs/release.md#signing-key).

## Check a change

Run the checks of the CI workflow before you push:

```sh
bun run fmt:check && bun run check && bun test && bun run build && bun audit
cd src-tauri
cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test && cargo deny check
```

- **Real app:** The tests cannot start the real app, because WebDriver does not support macOS. For a change that affects the window or the Slack page, follow the [manual verification](docs/architecture.md#manual-verification).
- **Check `CI`:** The check succeeds only if all jobs of the CI workflow succeed.
- **No runner:** GitHub sometimes cancels a macOS job, because no runner is available. The check `CI` then fails. To run the job again, use `gh run rerun <run ID> --failed`.

## Source code

| Path                             | Content                                                                             |
| -------------------------------- | ----------------------------------------------------------------------------------- |
| `src/`                           | The TypeScript that Tlack injects into the Slack page                               |
| `src-tauri/`                     | The Rust app: windows, menu, notifications, links, downloads, settings, and updates |
| `script/version.ts`              | Selects the version of a release or a nightly build                                 |
| `script/third-party-licenses.ts` | Collects the licenses of the dependencies for the packages                          |
| `script/updater-manifest.ts`     | Creates `latest.json`, which installed copies read to find an update                |
| `.github/workflows/ci.yml`       | Checks each pull request and each commit on `develop`                               |
| `.github/workflows/build.yml`    | Builds the packages for `nightly.yml` and `release.yml`                             |
| `.github/workflows/nightly.yml`  | Replaces the nightly build                                                          |
| `.github/workflows/release.yml`  | Publishes a release                                                                 |

The [architecture](docs/architecture.md) explains the modules, the security model, and the details that depend on Slack.

## Dependencies

- **Versions:** Keep each crate at its latest version. In the folder `src-tauri`, the command `cargo update --dry-run --verbose` lists the crates with a newer version.
- **Older versions:** If another crate needs an older version, write the reason above the entry in `src-tauri/Cargo.toml`.
- **Unused crates:** Remove each crate and each feature that the code does not use.

## Branches

| Branch    | Content                                            | Effect of each new commit                      |
| --------- | -------------------------------------------------- | ---------------------------------------------- |
| `develop` | The latest state. `develop` is the default branch. | A workflow replaces the prerelease `nightly`.  |
| `main`    | The released state                                 | A workflow publishes a release with a new tag. |

To submit a change:

1. Create a branch from `develop`.
2. Write the commit messages in the format of [Conventional Commits](https://www.conventionalcommits.org).
3. Open a pull request to `develop`.
4. After the check `CI` succeeds, merge the pull request with **Squash and merge** or **Rebase and merge**.

## Publish a release

1. Test the nightly build with the [manual verification](docs/architecture.md#manual-verification).
2. Open a pull request from `develop` to `main`:

   ```sh
   gh pr create --base main --head develop --title "Release" --body ""
   ```

3. After the check `CI` succeeds, merge the pull request with **Create a merge commit**.

The release workflow then builds the packages, and creates the tag and the release.
The document [Releases and updates](docs/release.md) explains the [format of the tag](docs/release.md#versions), the packages, the signing key, and the updates.

| Situation                                                                                                               | Action                                                                                                       |
| ----------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| You want to build the same commit again.                                                                                | Run `gh workflow run release.yml --ref main`. The release gets the next number.                              |
| You want to update the cask before the daily update of the [Homebrew tap](https://github.com/seijikohara/homebrew-tap). | Run `gh workflow run update.yml --repo seijikohara/homebrew-tap`.                                            |
| The release workflow fails.                                                                                             | Correct the cause, and run `gh workflow run release.yml --ref main`. A failed workflow publishes no release. |
| The release workflow fails, and a workflow file on `develop` has changed since the merge.                               | Merge `develop` into `main`. GitHub rejects a release whose workflow files differ from the default branch.   |
| A build of the nightly workflow fails.                                                                                  | Correct the cause, and run the workflow again. The previous nightly build stays available.                   |
| The publication of the nightly workflow fails.                                                                          | Run the workflow again, because some packages can be missing.                                                |

## Protected branches and tags

[Rulesets](https://github.com/seijikohara/tlack/rules) protect the branches and the release tags.
The rules apply to everyone, including administrators.

| Ruleset        | Target    | Rules                                                                                                   |
| -------------- | --------- | ------------------------------------------------------------------------------------------------------- |
| `develop`      | `develop` | No deletion and no force push. A change needs a pull request, a successful check, and a linear history. |
| `main`         | `main`    | No deletion and no force push. A change needs a pull request, a successful check, and a merge commit.   |
| `release tags` | `v*`      | Nobody can move or delete a tag.                                                                        |

The tag `nightly` has no protection, because each nightly build moves the tag.

## Write the documents

The [document standard](https://github.com/seijikohara/homebrew-tap/blob/main/docs/document-standard.md) applies to all apps of the Homebrew tap.
The most important rules:

- **Sentences:** Write one fact in each sentence, in the active voice, with at most 25 words.
- **Nouns:** Repeat the noun instead of a demonstrative such as `this` or `those`.
- **Facts:** State measured values and conditions. Do not state an opinion or a guess.
- **Form:** Prefer a list or a table to a long explanation.
- **README:** Describe what the app does for its user. Technical elements belong in `CONTRIBUTING.md`.
