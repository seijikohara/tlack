<div align="center">

<img src="src-tauri/icons/128x128@2x.png" alt="Icon of Tlack" width="112">

# Tlack

**Tlack shows Slack in its own window, without a bundled browser**

[![CI](https://github.com/seijikohara/tlack/actions/workflows/ci.yml/badge.svg?branch=develop)](https://github.com/seijikohara/tlack/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/seijikohara/tlack?label=release)](https://github.com/seijikohara/tlack/releases/latest)
[![License](https://img.shields.io/github/license/seijikohara/tlack)](LICENSE)

[Install](#install) | [First steps](#first-steps) | [Limits](#limits) | [User guide](docs/guide.md) | [Contribute](CONTRIBUTING.md)

</div>

Tlack is a desktop client for Slack on macOS, Windows, and Linux.

- **Size of the download:** Tlack uses the browser engine of your system, so the download for a Mac is smaller than 10 MB.
- **Notifications of the system:** A click on a notification opens the conversation.
- **Unread count:** The Dock icon shows the number of unread items.
- **One title bar:** On macOS, the window controls sit inside the top bar of Slack, as in the official app.
- **Downloads:** Files go to your download folder. A notification reports the end of each download, and a click on the notification shows the file.
- **Web links:** Links open in your default browser.
- **Slack links:** On macOS and Linux, Tlack can open the `slack://` links of other apps.
- **Updates:** Tlack offers each release, and checks the signature of the release before the installation.

> [!NOTE]
>
> - **Independence:** Tlack is an independent project. Slack Technologies, LLC and Salesforce, Inc. do not make, endorse, or support Tlack.
> - **Trademark:** "Slack" is a trademark of Slack Technologies, LLC.

## Install

| System  | Requirement                                                                       |
| ------- | --------------------------------------------------------------------------------- |
| macOS   | macOS 13 or later, on a Mac with Apple silicon or an Intel processor              |
| Windows | Windows 10 or later, 64-bit                                                       |
| Linux   | A 64-bit distribution with WebKitGTK 4.1, such as Ubuntu 22.04 or a later version |

Development uses macOS 26 on Apple silicon.
The automated tests also run on Windows and Linux, but nobody has tested the app on Windows or Linux by hand.

### Install with Homebrew on macOS

1. Run the command:

   ```sh
   brew install --cask seijikohara/tap/tlack
   ```

2. [Approve the app](#approve-the-app).

| Task                                            | Command                                             |
| ----------------------------------------------- | --------------------------------------------------- |
| Update the app                                  | `brew upgrade --cask tlack`                         |
| Remove the app                                  | `brew uninstall --cask tlack`                       |
| Remove the app, your settings, and your sign-in | `brew uninstall --zap --cask tlack`                 |
| Install the nightly build                       | `brew install --cask seijikohara/tap/tlack@nightly` |
| Update the nightly build                        | `brew upgrade --cask tlack@nightly`                 |

- **Release:** The cask contains a new release within one day.
- **Nightly build:** The build contains the latest commit of the `develop` branch. `brew upgrade` skips the build unless you name the cask, because the build has no version.
- **One cask:** You can install only one of the two casks at the same time.
- **Slack links:** If Tlack opens your `slack://` links, [return the links to the Slack app](docs/guide.md#return-the-links-to-the-slack-app) before you remove Tlack.

### Install without Homebrew

1. Download a package:

   | System                | Release                                                                                                                    | Nightly                                                                                                                                     |
   | --------------------- | -------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
   | macOS                 | [`Tlack-macos-universal.dmg`](https://github.com/seijikohara/tlack/releases/latest/download/Tlack-macos-universal.dmg)     | [`Tlack-nightly-macos-universal.dmg`](https://github.com/seijikohara/tlack/releases/download/nightly/Tlack-nightly-macos-universal.dmg)     |
   | Windows               | [`Tlack-windows-x64-setup.exe`](https://github.com/seijikohara/tlack/releases/latest/download/Tlack-windows-x64-setup.exe) | [`Tlack-nightly-windows-x64-setup.exe`](https://github.com/seijikohara/tlack/releases/download/nightly/Tlack-nightly-windows-x64-setup.exe) |
   | Linux, AppImage       | [`Tlack-linux-x64.AppImage`](https://github.com/seijikohara/tlack/releases/latest/download/Tlack-linux-x64.AppImage)       | [`Tlack-nightly-linux-x64.AppImage`](https://github.com/seijikohara/tlack/releases/download/nightly/Tlack-nightly-linux-x64.AppImage)       |
   | Linux, Debian package | [`Tlack-linux-x64.deb`](https://github.com/seijikohara/tlack/releases/latest/download/Tlack-linux-x64.deb)                 | [`Tlack-nightly-linux-x64.deb`](https://github.com/seijikohara/tlack/releases/download/nightly/Tlack-nightly-linux-x64.deb)                 |
   | Linux, RPM package    | [`Tlack-linux-x64.rpm`](https://github.com/seijikohara/tlack/releases/latest/download/Tlack-linux-x64.rpm)                 | [`Tlack-nightly-linux-x64.rpm`](https://github.com/seijikohara/tlack/releases/download/nightly/Tlack-nightly-linux-x64.rpm)                 |

2. Install the package:

   | Package        | Action                                                            |
   | -------------- | ----------------------------------------------------------------- |
   | `.dmg`         | Open the file, and move **Tlack** to the **Applications** folder. |
   | `-setup.exe`   | Open the file, and follow the steps of the installer.             |
   | `.AppImage`    | Make the file executable with `chmod +x`, and open the file.      |
   | `.deb`, `.rpm` | Install the file with the package manager of your distribution.   |

3. On macOS and Windows, [approve the app](#approve-the-app).

- **Release:** The build comes from the `main` branch.
- **Nightly build:** The build contains the latest commit of the `develop` branch. A nightly build replaces an installed release and keeps your sign-in.

> [!NOTE]
> A release updates itself after you accept the offer of Tlack. The user guide lists [all ways to update](docs/guide.md#update-tlack).

### Approve the app

macOS and Windows show a warning, because Tlack has no signature from a certificate that Apple or Microsoft trusts.

- **Reason:** The certificates cost a yearly fee, and the project does not have the certificates.
- **Repetition on macOS:** macOS asks again after each installation of a package, also after an update with Homebrew, because macOS cannot recognize two builds as the same app.

> [!IMPORTANT]
> Approve the app only if you trust the repository.

#### Approve the app on macOS

1. Open **Tlack**. macOS shows a warning.
2. In the warning, select **Done**, not **Move to Trash**.
3. Open **System Settings** > **Privacy & Security**.
4. Under **Security**, select **Open Anyway** next to the message about Tlack. The button disappears about one hour after step 1.
5. Enter your login password.

Apple describes the steps in [Safely open apps on your Mac](https://support.apple.com/en-us/102445).

#### Approve the installer on Windows

1. Open the installer. Microsoft Defender SmartScreen shows a warning.
2. Select **More info**.
3. Select **Run anyway**.

### Verify the download

GitHub signs a record of the origin of each package.
Before you open the package, run the command to make sure that the repository produced your download:

```sh
gh attestation verify Tlack-macos-universal.dmg --repo seijikohara/tlack
```

- **Other packages:** Use the name of your file, such as `Tlack-nightly-macos-universal.dmg`.
- **Error:** If the command reports an error, delete the package, and download the package again.

## First steps

| Goal                          | Action on macOS                                             | Action on Windows and Linux                                 |
| ----------------------------- | ----------------------------------------------------------- | ----------------------------------------------------------- |
| Sign in                       | Enter your workspace in the window.                         | Enter your workspace in the window.                         |
| Add a workspace               | In the workspace menu of Slack, select **Add a workspace**. | In the workspace menu of Slack, select **Add a workspace**. |
| Increase the size of the text | Press <kbd>⌘=</kbd>.                                        | Press <kbd>Ctrl+=</kbd>.                                    |
| Decrease the size of the text | Press <kbd>⌘-</kbd>.                                        | Press <kbd>Ctrl+-</kbd>.                                    |
| Use the default size          | Press <kbd>⌘0</kbd>.                                        | Press <kbd>Ctrl+0</kbd>.                                    |
| Load the page again           | Press <kbd>⌘R</kbd>.                                        | Press <kbd>Ctrl+R</kbd>.                                    |
| Look for a release            | Select **Tlack** > **Check for Updates…**.                  | Select **File** > **Check for Updates…**.                   |
| Start Tlack at login          | Select **Tlack** > **Start at Login**.                      | Not available                                               |
| Open `slack://` links         | Select **Tlack** > **Open Slack Links in Tlack**.           | On Linux, select **File** > **Open Slack Links in Tlack**.  |

The whole sign-in happens inside Tlack.

The [user guide](docs/guide.md) explains the notifications, the updates, all keyboard shortcuts, and the solutions of problems.

## Limits

- **Huddles:** Slack supports huddles only in Chrome and Firefox, not in the browser engines of macOS and Linux that Tlack uses.
- **Managed devices:** An organization can require a managed device for the sign-in. The rule can block Tlack while Safari works. The user guide explains [the reason and the solution](docs/guide.md#the-sign-in-fails-with-error-53003).
- **Slack links on Windows:** Tlack does not open `slack://` links on Windows, because Tlack cannot return the links to the Slack app afterwards.
- **Links to users, files, and apps:** Nobody has verified with the real Slack that the `slack://` links with the forms `user`, `file`, and `app` open the correct page.
- **Title bar on Windows and Linux:** The window has the standard title bar above the top bar of Slack, because Tlack combines the two bars only on macOS.
- **Unread count on Windows:** The icon in the taskbar shows no number, because the framework of Tlack supports the number only on macOS and Linux.
- **Changes by Slack:** Slack can change its web client at any time. After a change of the top bar on macOS, you cannot move the window by the top bar until you update Tlack.

## License

- **Tlack:** [MIT license](LICENSE)
- **Dependencies:** Each package contains the licenses of all dependencies in the file `ThirdPartyLicenses.txt`.
