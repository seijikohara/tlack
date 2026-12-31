<div align="center">

<img src="src-tauri/icons/128x128@2x.png" alt="" width="112">

# Tlack

**Slack in a small native window**

[![CI](https://github.com/seijikohara/tlack/actions/workflows/ci.yml/badge.svg?branch=develop)](https://github.com/seijikohara/tlack/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/seijikohara/tlack?label=release)](https://github.com/seijikohara/tlack/releases/latest)
[![License](https://img.shields.io/github/license/seijikohara/tlack)](LICENSE)

[Install](#install) | [User guide](docs/guide.md) | [Contribute](CONTRIBUTING.md)

</div>

Tlack is a desktop client for Slack, built with [Tauri](https://v2.tauri.app/).
It shows the Slack web client in the webview of your system instead of a bundled browser, so the download for a Mac is smaller than 10 MB.

- **Native notifications:** A click on a notification opens the conversation.
- **Unread count:** The Dock icon shows the number of unread items.
- **One title bar:** On macOS, the window controls sit inside the Slack top bar, as in the official app.
- **Downloads:** Files go to your download folder. A notification shows the finished file.
- **Links:** Web links open in your default browser. On macOS and Linux, Tlack can open the `slack://` links of other apps.
- **Automatic updates:** Tlack offers each new release and checks its signature before the installation.

Tlack is an independent project.
Slack Technologies, LLC and Salesforce, Inc. do not make, endorse, or support it.
"Slack" is a trademark of Slack Technologies, LLC.

## Install

| System  | Requirement                                                                       |
| ------- | --------------------------------------------------------------------------------- |
| macOS   | macOS 13 or later, on a Mac with Apple silicon or an Intel processor              |
| Windows | Windows 10 or later, 64-bit                                                       |
| Linux   | A 64-bit distribution with WebKitGTK 4.1, such as Ubuntu 22.04 or a later version |

The development uses macOS 26 on Apple silicon.
The automated tests also run on Windows and Linux, but nobody has tested the app there by hand.

### Install with Homebrew on macOS

1. Run this command:

   ```sh
   brew install --cask seijikohara/tap/tlack
   ```

2. [Approve the app](#approve-the-app).

To remove the app, run `brew uninstall --cask tlack`.
With the option `--zap`, Homebrew also removes your settings and your sign-in.

For the nightly build, use the cask `seijikohara/tap/tlack@nightly` instead.
It contains the latest commit of the `develop` branch.
You can install only one of the two casks.

### Install without Homebrew

1. Download a package:

   | System  | Release                                                                                                                                                                                                                                                                                         | Nightly                                                                                                                                                                                                                                                                                                                    |
   | ------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
   | macOS   | [`.dmg`](https://github.com/seijikohara/tlack/releases/latest/download/Tlack-macos-universal.dmg)                                                                                                                                                                                               | [`.dmg`](https://github.com/seijikohara/tlack/releases/download/nightly/Tlack-nightly-macos-universal.dmg)                                                                                                                                                                                                                 |
   | Windows | [`-setup.exe`](https://github.com/seijikohara/tlack/releases/latest/download/Tlack-windows-x64-setup.exe)                                                                                                                                                                                       | [`-setup.exe`](https://github.com/seijikohara/tlack/releases/download/nightly/Tlack-nightly-windows-x64-setup.exe)                                                                                                                                                                                                         |
   | Linux   | [`.AppImage`](https://github.com/seijikohara/tlack/releases/latest/download/Tlack-linux-x64.AppImage), [`.deb`](https://github.com/seijikohara/tlack/releases/latest/download/Tlack-linux-x64.deb), [`.rpm`](https://github.com/seijikohara/tlack/releases/latest/download/Tlack-linux-x64.rpm) | [`.AppImage`](https://github.com/seijikohara/tlack/releases/download/nightly/Tlack-nightly-linux-x64.AppImage), [`.deb`](https://github.com/seijikohara/tlack/releases/download/nightly/Tlack-nightly-linux-x64.deb), [`.rpm`](https://github.com/seijikohara/tlack/releases/download/nightly/Tlack-nightly-linux-x64.rpm) |

   A release comes from the `main` branch. A nightly build contains the latest commit of the `develop` branch.

2. Install the package. On macOS, open it and move **Tlack** to the **Applications** folder.
3. [Approve the app](#approve-the-app).

A nightly build replaces an installed release and keeps your sign-in.

### Approve the app

The packages have no signature from a certificate that Apple or Microsoft trusts.
Such certificates cost a yearly fee, and this project does not have them.
Approve the app only if you trust this repository.

On macOS, the system blocks the first start:

1. Open **Tlack**, and close the warning.
2. Open **System Settings**, and select **Privacy & Security**.
3. Scroll down to **Security**, and select **Open Anyway** next to the message about Tlack. The button disappears about one hour after step 1.
4. Enter your login password.

[Apple describes these steps](https://support.apple.com/en-us/102445) in more detail.

On Windows, Microsoft Defender SmartScreen shows a warning when you open the installer.
Select **More info**, and then **Run anyway**.

### Verify the download

GitHub signs a record of the origin of each package.
To make sure that this repository produced your download, run this command before you open the package:

```sh
gh attestation verify Tlack-macos-universal.dmg --repo seijikohara/tlack
```

For another package, use its file name.
If the command reports an error, delete the package and download it again.

## First steps

| Goal                    | Action                                                                               |
| ----------------------- | ------------------------------------------------------------------------------------ |
| Sign in                 | Enter your workspace in the window. The whole sign-in happens inside Tlack.          |
| Add another workspace   | Open the workspace menu of Slack, and select **Add a workspace**                     |
| Change the size of text | Press <kbd>⌘=</kbd> or <kbd>⌘-</kbd>. To return to the default, press <kbd>⌘0</kbd>. |
| Load the page again     | Press <kbd>⌘R</kbd>                                                                  |
| Look for a new release  | Select **Tlack > Check for Updates…**                                                |
| Start at login on macOS | Select **Tlack > Start at Login**                                                    |
| Open `slack://` links   | Select **Tlack > Open Slack Links in Tlack**. On Linux, open the **File** menu.      |

On Windows and Linux, press <kbd>Ctrl</kbd> instead of <kbd>⌘</kbd>. **Check for Updates…** is in the **File** menu.

The [user guide](docs/guide.md) explains the notifications, the updates, all keyboard shortcuts, and what to do when something fails.

## Limits

- **Huddles:** Slack supports huddles only in Chrome and Firefox, not in the webviews of macOS and Linux.
- **Managed devices:** An organization can require a managed device for the sign-in. Such a rule can block Tlack while Safari works. The [user guide](docs/guide.md#the-sign-in-fails-with-error-53003) explains the reason and what an administrator can change.
- **Slack links on Windows:** Tlack does not open `slack://` links on Windows, because it cannot return them to the Slack app afterwards.
- **Title bar on Windows and Linux:** Tlack uses the standard title bar there.
- **Changes by Slack:** Slack can change its web client at any time. If the top bar changes, you can no longer move the window by it until you update Tlack.

## License

Tlack uses the [MIT license](LICENSE).
Each package contains the licenses of all dependencies in the file `ThirdPartyLicenses.txt`.
