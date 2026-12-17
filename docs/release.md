# Releases and updates

A release builds tlack for macOS (Apple silicon and Intel), Windows, and Linux with `.github/workflows/release.yml`, and publishes the installers and the updater files on GitHub Releases. Installed copies of tlack check `latest.json` of the latest release at startup and from **Check for Updates…**.

## Signing key

The updater accepts only updates signed with the key whose public part is `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`.

- The private key is outside the repository: `~/.tauri/tlack.key` on the maintainer's machine. It has no password.
- CI reads the private key from the repository secret `TAURI_SIGNING_PRIVATE_KEY`. Register it once:

  ```sh
  gh secret set TAURI_SIGNING_PRIVATE_KEY --repo seijikohara/tlack < ~/.tauri/tlack.key
  ```

- Keep a backup of the private key. Without it, installed copies cannot receive updates; a new key requires every user to reinstall tlack.
- To use a password-protected key, generate it with `bun tauri signer generate -w ~/.tauri/tlack.key`, update the public key in `tauri.conf.json`, and register the password as the secret `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.

## Releasing a version

1. Set the version in `src-tauri/Cargo.toml` (the only place that holds it) and run `cargo check` in `src-tauri` to update `Cargo.lock`.
2. Commit the change on `main`, for example `chore: release 0.2.0`.
3. Tag the commit and push the tag:

   ```sh
   git tag v0.2.0
   git push origin v0.2.0
   ```

4. The workflow fails when the tag does not match the version in `Cargo.toml`. Otherwise it creates a draft release with the installers, the `.sig` files, and `latest.json`.
5. Check the draft: every platform has its installer, and `latest.json` lists `darwin-aarch64`, `darwin-x86_64`, `linux-x86_64`, and `windows-x86_64`.
6. Publish the draft. Installed copies see the update from then on, because the updater endpoint is `releases/latest/download/latest.json`.

## Local builds

A local build without the private key fails at the updater signing step. Build without updater artifacts instead:

```sh
bun tauri build --debug --bundles app -c '{"bundle":{"createUpdaterArtifacts":false}}'
```

The application is at `src-tauri/target/debug/bundle/macos/tlack.app`.

## Code signing

macOS builds have an ad-hoc signature (`signingIdentity: "-"`) and are not notarized; Windows builds are not signed. The README explains how users open them. Signing with an Apple Developer ID or a Windows certificate needs the certificates as repository secrets and the corresponding `tauri-action` environment variables.
