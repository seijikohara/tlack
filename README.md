# Tlack

Tlack is a lightweight Slack desktop client built with [Tauri 2](https://v2.tauri.app/). It shows the Slack web client from `https://app.slack.com` in the system webview and adds what a desktop application needs.

Tlack is an independent project. It is not affiliated with, endorsed by, or supported by Slack Technologies, LLC or Salesforce, Inc. "Slack" is a trademark of Slack Technologies, LLC.

## Features

- The Slack web client in a native window that uses the system webview (WebKit on macOS and Linux, WebView2 on Windows).
- On macOS, a title bar that merges with the Slack top bar, as in the official application. Drag the window by the empty area of the top bar and double-click it to zoom. Sign-in pages use the standard title bar.
- Native notifications for Slack messages. Clicking a notification opens the conversation.
- The unread count on the Dock icon (macOS) and on Linux launchers that show badges.
- Downloads to the download folder, with a notification that reveals the file.
- Links open in the default browser. Sign-in pop-ups from integrations open in a Tlack window, and adding a workspace signs in within Tlack.
- Zoom (Command or Control with `=`, `-`, and `0`) that persists across launches, reload, and history navigation.
- Window size and position that persist across launches. On macOS, closing the window hides it; click the Dock icon to show it again.
- Automatic updates from GitHub Releases, verified with a signature.

## Install

Download the installer for your platform from [GitHub Releases](https://github.com/seijikohara/tlack/releases):

| Platform              | File                                      |
| --------------------- | ----------------------------------------- |
| macOS (Apple silicon) | `Tlack_<version>_aarch64.dmg`             |
| macOS (Intel)         | `Tlack_<version>_x64.dmg`                 |
| Windows               | `Tlack_<version>_x64-setup.exe` or `.msi` |
| Linux                 | `.AppImage`, `.deb`, or `.rpm`            |

To try the latest state of `main` before a release, download a [nightly build](https://github.com/seijikohara/tlack/releases/tag/nightly). Nightly builds are not tested releases. They replace an installed release and do not update to newer nightly builds.

The macOS application has an ad-hoc signature and is not notarized by Apple. On the first launch, macOS refuses to open it. Open it once from **System Settings > Privacy & Security > Open Anyway**, or remove the quarantine attribute:

```sh
xattr -d com.apple.quarantine /Applications/Tlack.app
```

The Windows installer is not code signed, so Microsoft Defender SmartScreen shows a warning. Choose **More info > Run anyway**.

## Limitations

- Huddles do not work: Slack supports huddles in Chrome and Firefox only, not in WebKit.
- The integrated title bar exists on macOS only. Windows and Linux use the standard title bar.
- Organizations that require a managed or compliant device for sign-in can block Tlack. For example, Microsoft Entra ID Conditional Access rejects the sign-in with error 53003, because the Microsoft Enterprise SSO plug-in passes the device identity only to the applications that the organization allows. The administrator can allow Tlack by adding the bundle identifier `io.github.seijikohara.tlack` to the `AppAllowList` of the plug-in. Safari on the same device is not affected.
- `slack://` links and the "open in the Slack app" sign-in flow are not supported.
- Slack can change its web client at any time. When it changes the top bar, dragging the window by the top bar stops working until Tlack is updated; everything else keeps working.

## Development

Requirements:

- [Bun](https://bun.sh/) 1.4.5 or later
- [Rust](https://www.rust-lang.org/tools/install); `rust-toolchain.toml` selects the version
- The [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform

```sh
bun install
bun run build      # Build the injected script; cargo needs it
bun tauri dev      # Run Tlack
```

Run the checks that CI runs:

```sh
bun run fmt:check && bun run check && bun test && bun run build
cd src-tauri
cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test && cargo deny check
```

See [CLAUDE.md](CLAUDE.md) for every command, [docs/architecture.md](docs/architecture.md) for the design, and [docs/release.md](docs/release.md) for releases.

## License

[MIT](LICENSE)
