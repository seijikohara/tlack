# Releases and updates

The document is for maintainers of Tlack, and explains how the two channels work.
For the steps of a release, read [Publish a release](../CONTRIBUTING.md#publish-a-release).

| Channel | Source              | Workflow                        | Example of a version     | Tag             |
| ------- | ------------------- | ------------------------------- | ------------------------ | --------------- |
| Release | A push to `main`    | `.github/workflows/release.yml` | `2027.01.05-1`           | `v2027.01.05-1` |
| Nightly | A push to `develop` | `.github/workflows/nightly.yml` | `2027.01.05-0.nightly.7` | `nightly`       |

Both workflows have the same structure:

```mermaid
flowchart LR
    push["Push to main or develop"]
    version["script/version.ts selects the version"]
    build["build.yml builds the packages for macOS, Windows, and Linux"]
    attest["actions/attest signs the record of the origin"]
    publish["The workflow publishes the packages"]
    push --> version --> build --> attest --> publish
```

Before the first step, the release workflow also checks that the [signing key](#signing-key) exists.
After the build, the release workflow also creates `latest.json`.

## Versions

A release has a tag with the format `vYYYY.MM.DD-N`.
`script/version.ts` selects the version from the current date and the release tags:

| Part   | Release                                        | Nightly build                                    |
| ------ | ---------------------------------------------- | ------------------------------------------------ |
| Date   | The date in Japan at the start of the workflow | The date in Japan at the start of the workflow   |
| Number | The next number of the date, from 1            | The number of the last release on the date, or 0 |
| Suffix | None                                           | `nightly` and the number of the workflow run     |

- **Order:** A nightly build is newer than the last release and older than the next release.
- **Leading zeros:** [Semantic Versioning](https://semver.org) forbids leading zeros, and the updater needs Semantic Versioning. The packages and `latest.json` therefore contain `2027.1.5-1` for the release `2027.01.05-1`.
- **Display:** The dialogs and the About panel of macOS show the version with the zeros. The function `display_version` in `src-tauri/src/version.rs` adds the zeros.
- **Development builds:** The version in `src-tauri/Cargo.toml` stays `0.0.0`. Do not change the version for a release.

## Packages

Both workflows call `.github/workflows/build.yml`, so each nightly build also tests the release build.
Only a release creates the signed packages for the updater and `latest.json`.

| System  | File                               | Purpose                                 |
| ------- | ---------------------------------- | --------------------------------------- |
| macOS   | `Tlack-macos-universal.dmg`        | Installation on Apple silicon and Intel |
| macOS   | `Tlack-macos-universal.app.tar.gz` | Update, only in a release               |
| Windows | `Tlack-windows-x64-setup.exe`      | Installation and update                 |
| Linux   | `Tlack-linux-x64.AppImage`         | Installation and update                 |
| Linux   | `Tlack-linux-x64.deb`              | Installation and update                 |
| Linux   | `Tlack-linux-x64.rpm`              | Installation and update                 |

- **Nightly packages:** The names of nightly packages start with `Tlack-nightly`.
- **Names without a version:** The names contain no version, so the download links in the README never change.
- **No MSI package:** Windows Installer limits the first number of a version to [255](https://learn.microsoft.com/windows/win32/msi/productversion), and a year is higher.
- **Licenses:** Each package contains the licenses of the dependencies, which `script/third-party-licenses.ts` collects. The script fails if a dependency has no license text.
- **Origin:** GitHub stores a signed record of the origin of each package (`actions/attest`).

## Signing key

The updater accepts only packages from the holder of the private key.

| Key         | Place                                                                                  |
| ----------- | -------------------------------------------------------------------------------------- |
| Public key  | `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`                                |
| Private key | `~/.tauri/tlack.key` on the computer of the maintainer, and a secret of the repository |

- **Repository:** The files of the repository do not contain the private key.
- **Password:** The private key has no password.
- **Secret:** The release workflow reads the private key from the repository secret `TAURI_SIGNING_PRIVATE_KEY`. Without the secret, the workflow stops before the build.

Register the secret once:

```sh
gh secret set TAURI_SIGNING_PRIVATE_KEY --repo seijikohara/tlack < ~/.tauri/tlack.key
```

> [!CAUTION]
> Keep a backup of the private key. Without the private key, installed copies cannot get updates, and every user must install Tlack again.

## Updates

Installed copies read `releases/latest/download/latest.json` at each start and after **Check for Updates…**.
`script/updater-manifest.ts` creates the file from the signatures of the packages.

- **Check of the packages:** The script fails if a package is missing or if a signature belongs to another key.
- **Complete releases:** A release appears with all its files at once, so an installed copy never sees an incomplete release.

GitHub leaves prereleases out of `releases/latest`, so the channels offer different updates:

| Installed build | Offered update                                                                                                    |
| --------------- | ----------------------------------------------------------------------------------------------------------------- |
| Release         | The next release, but never a nightly build                                                                       |
| Nightly build   | The next release, but not a newer nightly build. The [order of the versions](#versions) makes the offer possible. |

## Nightly builds

- **Condition for a change:** The packages change only after the builds for all systems succeed. The workflow does not wait for the CI workflow.
- **Several commits:** When several commits arrive during a build, the workflow builds only the latest commit next.
- **Installation:** A nightly build has the same name and bundle identifier as a release. The installation replaces the release and keeps the data of the user.
- **Signing key:** The build needs no signing key, because the build creates no packages for the updater.
- **Pull requests:** A pull request that changes the build runs the workflow without a publication. To test the packages, download the artifacts of the run.

## Code signing

| System  | State                                                                                      | Variables for a certificate                                                  |
| ------- | ------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------- |
| macOS   | The app has an ad hoc signature (`signingIdentity: "-"`). Apple has not notarized the app. | [Tauri: macOS code signing](https://v2.tauri.app/distribute/sign/macos/)     |
| Windows | The installer has no signature.                                                            | [Tauri: Windows code signing](https://v2.tauri.app/distribute/sign/windows/) |

A trusted signature needs a paid certificate for each system. To use a certificate:

1. Add the certificate as a repository secret.
2. Pass the secret to the build step in `build.yml`.
