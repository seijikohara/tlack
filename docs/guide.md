# Use Tlack

This guide is for people who installed Tlack.
For the installation, read the [README](../README.md#install).

- [Sign in](#sign-in)
- [Use the window](#use-the-window)
- [Start Tlack at login](#start-tlack-at-login)
- [Open Slack links in Tlack](#open-slack-links-in-tlack)
- [Read the notifications](#read-the-notifications)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Update Tlack](#update-tlack)
- [Solve a problem](#solve-a-problem)

## Sign in

At the first start, the window shows the sign-in page of Slack.
Enter your workspace, and follow the steps of Slack or of your organization.
Tlack keeps the sign-in after you quit.

To add another workspace, open the workspace menu of Slack and select **Add a workspace**.
The sign-in page opens in the Tlack window, and not in your browser.

## Use the window

| Goal                     | Action                                                               |
| ------------------------ | -------------------------------------------------------------------- |
| Move the window on macOS | Drag an empty area of the Slack top bar                              |
| Zoom the window on macOS | Double-click an empty area of the Slack top bar                      |
| Hide the window on macOS | Press <kbd>⌘W</kbd>. Tlack continues to run and shows notifications. |
| Show the hidden window   | Click the Dock icon, or start Tlack again                            |
| Upload a file            | Drop it on a conversation                                            |
| Open a web link          | Click it. It opens in your default browser.                          |

Tlack remembers the size and the position of the window, and the size of the text.

A file that you download goes to your download folder.
If the folder already contains a file with the same name, Tlack adds a number to the name.

## Start Tlack at login

On macOS, Tlack can start when you log in.
Select **Tlack > Start at Login**. A check mark shows that the function is on.
To turn it off, select the command again.

While the function is on, the System Settings list Tlack in the login items.
If you remove Tlack there, the check mark disappears.

## Open Slack links in Tlack

Other apps and web pages can contain links that start with `slack://`.
On macOS and Linux, Tlack can open them in its window.

| Goal                              | Action on macOS                                            | Action on Linux                                                          |
| --------------------------------- | ---------------------------------------------------------- | ------------------------------------------------------------------------ |
| Open the links in Tlack           | Select **Tlack > Open Slack Links in Tlack**               | Select **File > Open Slack Links in Tlack**                              |
| Return the links to the Slack app | Select the command again. The Slack app must be installed. | Select the command again. The system then selects another installed app. |
| Remove Tlack                      | Return the links first, and then remove the app            | Return the links first, and then remove the package                      |

A check mark shows that Tlack opens the links.
Tlack does not change the app for the links until you select the command.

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
- **Sign-in links:** Tlack does not sign you in with a link. Enter your workspace in the window instead.

## Read the notifications

Slack decides which messages create a notification, and it plays the sound.
To change that, open the notification settings of Slack.

At the first notification, macOS asks for permission.
If you see no notifications, open **System Settings > Notifications > Tlack** and allow them.

The Dock icon shows the number of unread items that Slack reports.
On Linux, the count appears only on launchers that support it.

## Keyboard shortcuts

These shortcuts belong to Tlack.
Slack handles its own shortcuts, such as <kbd>⌘K</kbd>.

| Action                        | macOS         | Windows and Linux |
| ----------------------------- | ------------- | ----------------- |
| Load the page again           | <kbd>⌘R</kbd> | <kbd>Ctrl+R</kbd> |
| Increase the size of the text | <kbd>⌘=</kbd> | <kbd>Ctrl+=</kbd> |
| Decrease the size of the text | <kbd>⌘-</kbd> | <kbd>Ctrl+-</kbd> |
| Use the default size          | <kbd>⌘0</kbd> | <kbd>Ctrl+0</kbd> |
| Go back                       | <kbd>⌘[</kbd> | <kbd>Ctrl+[</kbd> |
| Go forward                    | <kbd>⌘]</kbd> | <kbd>Ctrl+]</kbd> |

## Update Tlack

Tlack looks for a new release at each start and offers to install it.
To look for a release at any time, select **Tlack > Check for Updates…**. On Windows and Linux, the command is in the **File** menu.
Tlack installs an update only if its signature belongs to this project.

| Installation           | How to update                                                                                              |
| ---------------------- | ---------------------------------------------------------------------------------------------------------- |
| Release                | Accept the offer of Tlack                                                                                  |
| Release, with Homebrew | Accept the offer of Tlack, or run `brew upgrade --cask tlack`. The cask gets a new release within one day. |
| Nightly build          | Download the package again                                                                                 |
| Nightly, with Homebrew | Run `brew upgrade --cask tlack@nightly`. Homebrew skips the cask unless you name it.                       |

A nightly build does not look for a newer nightly build.
It offers the next release, and that release then replaces the nightly build.

## Solve a problem

### The page stays empty or stops loading

Press <kbd>⌘R</kbd> or <kbd>Ctrl+R</kbd> to load the page again.
If that does not help, quit Tlack and start it again.

### The sign-in fails with error 53003

Your organization uses Microsoft Entra ID and requires a managed device.
On a Mac, the Microsoft Enterprise SSO plug-in proves the identity of the device only for apps that the organization allows.
Safari is one of them, so the sign-in there succeeds.

An administrator can allow Tlack.
The setting is `AppAllowList` of the plug-in, and the value to add is the bundle identifier `io.github.seijikohara.tlack`.

### Report a problem

Open an [issue](https://github.com/seijikohara/tlack/issues), and describe what you did and what happened.
Add the version from **Tlack > About Tlack**. On Windows and Linux, **File > Check for Updates…** shows the version.

The log can help to find the cause.
On macOS, it is in the folder `~/Library/Logs/io.github.seijikohara.tlack`.
An issue is public, so read the log before you attach it and remove private information.
