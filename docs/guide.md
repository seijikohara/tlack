# Use Tlack

The guide is for people who installed Tlack. For the installation, read the [README](../README.md#install).

- [Sign in](#sign-in)
- [Use the window](#use-the-window)
- [Start Tlack at login](#start-tlack-at-login)
- [Open Slack links in Tlack](#open-slack-links-in-tlack)
- [Read the notifications](#read-the-notifications)
- [Update Tlack](#update-tlack)
- [Solve a problem](#solve-a-problem)
- [Keyboard shortcuts](#keyboard-shortcuts)

## Sign in

At the first start, the window shows the sign-in page of Slack.

1. Enter your workspace.
2. Follow the steps of Slack or of your organization.

Tlack keeps the sign-in after you quit.

To add another workspace:

1. Open the workspace menu of Slack.
2. Select **Add a workspace**. The sign-in page opens in the Tlack window, not in your browser.
3. Sign in to the workspace.

## Use the window

| Goal                     | Action                                                               |
| ------------------------ | -------------------------------------------------------------------- |
| Move the window on macOS | Drag an empty area of the top bar of Slack.                          |
| Zoom the window on macOS | Double-click an empty area of the top bar of Slack.                  |
| Hide the window on macOS | Press <kbd>⌘W</kbd>. Tlack continues to run and shows notifications. |
| Show the hidden window   | Click the Dock icon, or start Tlack again.                           |
| Upload a file            | Drop the file on a conversation.                                     |
| Open a web link          | Click the link. The link opens in your default browser.              |

- **Window:** Tlack remembers the size and the position of the window, and the size of the text.
- **Downloads:** A file that you download goes to your download folder. If the folder contains a file with the same name, Tlack adds a number to the name.

## Start Tlack at login

On macOS, Tlack can start when you log in.

| Goal                    | Action                                                                        |
| ----------------------- | ----------------------------------------------------------------------------- |
| Start Tlack at login    | Select **Tlack** > **Start at Login**. A check mark shows the state.          |
| Stop the start at login | Select the command again, or remove Tlack from the login items of the system. |

The login items are in the System Settings. If you remove Tlack from the login items, the check mark disappears.

## Open Slack links in Tlack

Other apps and web pages can contain links that start with `slack://`.
On macOS and Linux, Tlack can open the links in its window.

- **Default:** The installation and the updates of Tlack do not change the app for the links. Only the command in the menu changes the app.
- **Check mark:** A check mark next to the command shows that Tlack opens the links.
- **Link to the current page:** If the window already shows the page of the link, Tlack only brings the window to the front.
- **Link to another page:** Tlack loads the page of the link. The load ends an unfinished upload and an unfinished recording.
- **Unfinished text:** Tlack does not save the text that you write. After a load, the text remains only if Slack saved the text.
- **Closed window on Linux:** If you close the main window while a pop-up window is open, a link opens the main window again.
- **Windows:** Tlack has no command for the links, because Tlack [cannot return the links](../README.md#limits) to the Slack app.

### Make Tlack the default app

| System | Action                                            |
| ------ | ------------------------------------------------- |
| macOS  | Select **Tlack** > **Open Slack Links in Tlack**. |
| Linux  | Select **File** > **Open Slack Links in Tlack**.  |

If you move the AppImage on Linux, start Tlack once from the new place. Tlack then corrects the registration for the links.

### Return the links to the Slack app

| System | Action                                                  | App that opens the links afterwards             |
| ------ | ------------------------------------------------------- | ----------------------------------------------- |
| macOS  | Select **Tlack** > **Open Slack Links in Tlack** again. | The Slack app, which must be installed          |
| Linux  | Select **File** > **Open Slack Links in Tlack** again.  | Another installed app, which the system selects |

On Linux, the file `~/.local/share/applications/tlack-handler.desktop` remains after you return the links. The file has no effect on the links.

> [!IMPORTANT]
> Return the links before you remove Tlack. Without Tlack, you cannot use the command.

If macOS cannot find the Slack app, Tlack shows the message "the Slack app is not installed", and continues to open the links.
Install the Slack app, and select the command again.

### Find the page of a link

The form of a link selects the page:

| Link                                            | Page                           |
| ----------------------------------------------- | ------------------------------ |
| `slack://open?team=<workspace>`                 | The workspace                  |
| `slack://channel?team=<workspace>&id=<channel>` | The channel                    |
| `slack://user?team=<workspace>&id=<person>`     | The direct message             |
| `slack://file?team=<workspace>&id=<file>`       | The file                       |
| `slack://app?team=<workspace>&id=<app>`         | The conversation with the app  |
| All other links, such as `slack://open`         | The current page of the window |

- **Identifiers:** A link must contain the identifiers of Slack, such as `T0123ABCD`. Slack does not support names in links.
- **Unverified forms:** Nobody has verified the forms `user`, `file`, and `app` with the real Slack.
- **Sign-in links:** Tlack does not sign you in with a link. Enter your workspace in the window instead.

## Read the notifications

- **Selection and sound:** Slack decides which messages create a notification, and plays the sound. To change the selection or the sound, open the notification settings of Slack.
- **Click:** A click on a notification opens the conversation. For a finished download, a click shows the file.
- **Permission on macOS:** At the first notification, macOS asks for permission. If you see no notifications, open **System Settings** > **Notifications** > **Tlack**, and allow the notifications.

The number of unread items comes from Slack:

| System  | Place of the number                                               |
| ------- | ----------------------------------------------------------------- |
| macOS   | The Dock icon                                                     |
| Linux   | The icon in the launcher, if the launcher supports a number       |
| Windows | The title of the window. The icon in the taskbar shows no number. |

## Update Tlack

Tlack looks for a release at each start, and offers the installation.

| Goal                                    | Action                                                        |
| --------------------------------------- | ------------------------------------------------------------- |
| Install the offered release             | Select **Install and Restart**.                               |
| Keep the installed version              | Select **Later**. Tlack offers the release at the next start. |
| Look for a release on macOS             | Select **Tlack** > **Check for Updates…**.                    |
| Look for a release on Windows and Linux | Select **File** > **Check for Updates…**.                     |

- **Signature:** Tlack installs an update only if the signature of the update belongs to the project.
- **Password on Linux:** The update of a `.deb` or `.rpm` package asks for the password of an administrator. An AppImage replaces its own file.

The way to update depends on the installation:

| Installation                 | Action                                                                                                         |
| ---------------------------- | -------------------------------------------------------------------------------------------------------------- |
| Release                      | Accept the offer of Tlack.                                                                                     |
| Release, with Homebrew       | Accept the offer of Tlack, or run `brew upgrade --cask tlack`. The cask contains a new release within one day. |
| Nightly build                | Download the package again, and install the package.                                                           |
| Nightly build, with Homebrew | Run `brew upgrade --cask tlack@nightly`. Homebrew skips the cask unless you name the cask.                     |

> [!NOTE]
> A nightly build does not look for a newer nightly build. The build offers the next release, and the release then replaces the nightly build.

## Solve a problem

### The page stays empty or stops loading

1. Press <kbd>⌘R</kbd> on macOS, or <kbd>Ctrl+R</kbd> on Windows and Linux. Tlack loads the page again.
2. If the page stays empty, quit Tlack, and start Tlack again.

### The sign-in fails with error 53003

Your organization uses Microsoft Entra ID, and requires a managed device.

- **Reason:** On a Mac, the Microsoft Enterprise SSO plug-in proves the identity of the device only for apps that the organization allows.
- **Safari:** Safari is an allowed app, so the sign-in in Safari succeeds.
- **Solution:** An administrator can allow Tlack. The administrator adds the bundle identifier `io.github.seijikohara.tlack` to the setting `AppAllowList` of the plug-in.

### Report a problem

1. Find the version:
   - On macOS, select **Tlack** > **About Tlack**.
   - On Windows and Linux, select **File** > **Check for Updates…**.
2. Open an [issue](https://github.com/seijikohara/tlack/issues). Describe what you did and what happened, and add the version.
3. If the log shows the cause, attach the log.

The place of the log depends on the system:

| System  | Folder                                            |
| ------- | ------------------------------------------------- |
| macOS   | `~/Library/Logs/io.github.seijikohara.tlack`      |
| Windows | `%LOCALAPPDATA%\io.github.seijikohara.tlack\logs` |
| Linux   | `~/.local/share/io.github.seijikohara.tlack/logs` |

> [!WARNING]
> An issue is public. Read the log before you attach the log, and remove private information.

## Keyboard shortcuts

The shortcuts in the table belong to Tlack. Slack handles its own shortcuts, such as <kbd>⌘K</kbd>.

| Action                        | macOS         | Windows and Linux |
| ----------------------------- | ------------- | ----------------- |
| Load the page again           | <kbd>⌘R</kbd> | <kbd>Ctrl+R</kbd> |
| Increase the size of the text | <kbd>⌘=</kbd> | <kbd>Ctrl+=</kbd> |
| Decrease the size of the text | <kbd>⌘-</kbd> | <kbd>Ctrl+-</kbd> |
| Use the default size          | <kbd>⌘0</kbd> | <kbd>Ctrl+0</kbd> |
| Go back                       | <kbd>⌘[</kbd> | <kbd>Ctrl+[</kbd> |
| Go forward                    | <kbd>⌘]</kbd> | <kbd>Ctrl+]</kbd> |
