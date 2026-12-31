# Releases and updates

This document is for maintainers of Tlack.
It explains how the two channels work. For the steps of a release, read [CONTRIBUTING](../CONTRIBUTING.md#publish-a-release).

| Channel | Source              | Workflow                        | Example of a version     | Tag             |
| ------- | ------------------- | ------------------------------- | ------------------------ | --------------- |
| Release | A push to `main`    | `.github/workflows/release.yml` | `2027.01.05-1`           | `v2027.01.05-1` |
| Nightly | A push to `develop` | `.github/workflows/nightly.yml` | `2027.01.05-0.nightly.7` | `nightly`       |

## Versions

`script/version.ts` selects the version from the current date and the release tags:

| Part   | Release                             | Nightly build                                    |
| ------ | ----------------------------------- | ------------------------------------------------ |
| Date   | The date in Japan                   | The date in Japan                                |
| Number | The next number of the date, from 1 | The number of the last release on the date, or 0 |
| Suffix | None                                | `nightly` and the number of the workflow run     |

- **Order:** A nightly build is newer than the last release and older than the next release.
- **Leading zeros:** [Semantic Versioning](https://semver.org) forbids leading zeros, and the updater needs Semantic Versioning. The packages and `latest.json` therefore contain `2027.1.5-1` for the release `2027.01.05-1`.
- **Display:** The dialogs and the About panel of macOS show the version with the zeros. The function `display_version` in `src-tauri/src/version.rs` adds them.
- **Development builds:** The version in `src-tauri/Cargo.toml` stays `0.0.0`. Do not change it for a release.

## Packages

Both workflows call `.github/workflows/build.yml`, so each nightly build also tests the release build.
The signed packages for the updater and `latest.json` are an exception: only a release creates them.

| System  | File                                           | Purpose                                 |
| ------- | ---------------------------------------------- | --------------------------------------- |
| macOS   | `Tlack-macos-universal.dmg`                    | Installation on Apple silicon and Intel |
| macOS   | `Tlack-macos-universal.app.tar.gz`             | Update, only in a release               |
| Windows | `Tlack-windows-x64-setup.exe`                  | Installation and update                 |
| Linux   | `Tlack-linux-x64.AppImage`, `.deb`, and `.rpm` | Installation and update                 |

- The names of nightly packages start with `Tlack-nightly`.
- The names contain no version, so the download links in the README never change.
- There is no MSI package. Windows Installer limits the first number of a version to [255](https://learn.microsoft.com/windows/win32/msi/productversion), and a year is higher.
- Each package contains the licenses of the dependencies, which `script/third-party-licenses.ts` collects. The script fails if a new dependency has no license text.
- GitHub stores a signed record of the origin of each package (`actions/attest`).

## Signing key

The updater accepts only packages from the holder of the private key.
The public key is `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`.

- The private key is not in the repository. The maintainer has it in `~/.tauri/tlack.key`. It has no password.
- The release workflow reads it from the repository secret `TAURI_SIGNING_PRIVATE_KEY`. Without the secret, the workflow stops before the build. Register the secret once:

  ```sh
  gh secret set TAURI_SIGNING_PRIVATE_KEY --repo seijikohara/tlack < ~/.tauri/tlack.key
  ```

- Keep a backup of the private key. Without it, installed copies cannot get updates, and every user must install Tlack again.

## Updates

Installed copies read `releases/latest/download/latest.json` at each start and after **Check for Updates…**.
`script/updater-manifest.ts` creates the file from the signatures of the packages.
The script fails if a package is missing or if a signature belongs to another key.

A release appears with all its files at once, so an installed copy never sees an incomplete release.

GitHub leaves prereleases out of `releases/latest`. The channels therefore behave as follows:

- A release never offers a nightly build.
- A nightly build offers the next release, but not a newer nightly build. The [order of the versions](#versions) makes this possible.

## Nightly builds

- The packages change only after the builds for all systems succeed. The workflow does not wait for the CI workflow.
- When several commits arrive during a build, only the latest of them is built next.
- A nightly build has the same name and bundle identifier as a release. Its installation replaces the release and keeps the data of the user.
- The build needs no signing key, because it creates no packages for the updater.
- A pull request that changes the build runs it without publishing. To test the packages, download the artifacts of the run.

## Code signing

The macOS app has an ad hoc signature (`signingIdentity: "-"`), and Apple has not notarized it.
The Windows installer has no signature.
Both need paid certificates. With certificates, add them as repository secrets and pass them to the build step in `build.yml`.
Tauri describes the variables for [macOS](https://v2.tauri.app/distribute/sign/macos/) and [Windows](https://v2.tauri.app/distribute/sign/windows/).
