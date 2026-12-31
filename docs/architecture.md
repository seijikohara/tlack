# Architecture

The document is for developers who change Tlack. For the build and the branches, read [CONTRIBUTING](../CONTRIBUTING.md).

Tlack has two parts:

- **Rust application (`src-tauri/`):** The application owns the windows, the menu, the notifications, the downloads, the settings, and the updates.
- **TypeScript initialization script (`src/`):** Rust injects the script into the Slack page of the main window. `bun build` bundles the script into `dist/tlack-inject.js`, and `src-tauri/src/inject.rs` embeds the bundle with `include_str!`.

```mermaid
flowchart LR
    subgraph page["Slack page in the main window (untrusted)"]
        slack["Scripts of Slack"]
        script["Injected script (src/)"]
    end
    subgraph rust["Rust application (src-tauri/)"]
        command["Command notify"]
        hooks["Hooks for title, navigation, and downloads"]
        other["Menu, settings, and updater"]
    end
    slack -- "new Notification()" --> script
    script -- "IPC, limited by the capability" --> command
    slack -- "events of the webview" --> hooks
    command -- "click on a notification" --> script
```

## Security model

The main window loads `https://app.slack.com/client`, which is remote content.

- **Trust:** Tlack treats every script on the page as untrusted, including the third-party scripts that Slack loads.
- **Reason:** All scripts on the page can see `window.__TAURI_INTERNALS__.invoke`.

The capability `src-tauri/capabilities/slack-remote.json` is the only grant of IPC access:

| Setting                                      | Value                       | Reason                                                                                                                           |
| -------------------------------------------- | --------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| `local`                                      | `false`                     | Tlack serves no local pages.                                                                                                     |
| `windows`                                    | `["main"]`                  | Pop-up windows get no IPC.                                                                                                       |
| `remote.urls`                                | `["https://app.slack.com"]` | Sign-in pages, identity providers, and other origins get no IPC.                                                                 |
| `allow-notify`                               | granted                     | The notifications of the page must reach Rust.                                                                                   |
| `core:window:allow-start-dragging`           | granted                     | The script `drag.js` of Tauri starts a window drag from the top bar.                                                             |
| `core:window:allow-internal-toggle-maximize` | granted                     | `drag.js` zooms the window on a double-click.                                                                                    |
| `notification:allow-is-permission-granted`   | granted                     | The script of the notification plugin queries the permission on every page load. Without the grant, the query fails in the page. |

`src-tauri/src/ipc_acl_tests.rs` tests the capability against the real configuration on the mock runtime.

### Keep the Slack page remote

`tauri.conf.json` sets neither `build.frontendDist` nor `build.devUrl`.

- **Reason:** Tauri treats every page under the two URLs as local content of the application. A Slack URL in one of the settings would take the Slack page out of the remote capability. Tauri would then reject every IPC call from the page.
- **Limit of the IPC tests:** Bundled builds read `build.frontendDist`, but `cargo test` and `bun tauri dev` read only `build.devUrl`. The IPC tests therefore cannot show the difference.
- **Test of the configuration:** `the_configuration_declares_no_remote_frontend` checks the configuration instead.

### Work without IPC

All other functions run in Rust without IPC:

| Function                                             | Source                                                                 |
| ---------------------------------------------------- | ---------------------------------------------------------------------- |
| Badge and window title                               | `on_document_title_changed`                                            |
| Zoom, reload, history navigation, and the login item | The menu                                                               |
| Check, download, and installation of an update       | The updater in Rust                                                    |
| Links and pop-ups                                    | `on_navigation` and `on_new_window`                                    |
| `slack://` links of other applications               | A system event or an argument, as [Slack links](#slack-links) explains |

## Modules

### Rust (`src-tauri/src/`)

| Module                   | Responsibility                                                                          |
| ------------------------ | --------------------------------------------------------------------------------------- |
| `lib.rs`                 | Plugin registration (single-instance first), commands, setup, and run events            |
| `window.rs`              | Main window, pop-up windows, switch of the title bar style, and hide on close (macOS)   |
| `toolbar.rs`             | Empty toolbar that centers the traffic lights in the top bar of Slack (macOS)           |
| `navigation.rs`          | Policies for navigations and new windows (pure functions)                               |
| `slack.rs`               | Slack URLs and hosts, and the page that a `slack://` link names                         |
| `deep_link.rs`           | Receives `slack://` links and opens the page of a link in the main window               |
| `link_handler.rs`        | Application that the system opens `slack://` links with (macOS and Linux)               |
| `inject.rs`              | Initialization script: configuration prelude and the bundle                             |
| `notification.rs`        | Command `notify`, validation, native notifications, and routing of clicks               |
| `download.rs`            | Download destinations and the notification at the end of a download                     |
| `title.rs`               | Unread state from the page title, and updates of the badge                              |
| `permissions.rs`         | Policy for the media permissions of Slack pages                                         |
| `menu.rs`                | Application menu and its actions                                                        |
| `login_item.rs`          | Login item that starts Tlack at login (macOS). macOS keeps the state of the login item. |
| `dialog.rs`              | Message dialogs as sheets on the main window                                            |
| `zoom.rs`, `settings.rs` | Range and steps of the zoom, and the settings in `settings.json`                        |
| `user_agent.rs`          | User agent of Safari for WebKit                                                         |
| `updater.rs`             | Checks for updates, and the installation                                                |
| `version.rs`             | The version in the form of the release tags                                             |
| `error.rs`               | Error type, which commands serialize as a message                                       |

### TypeScript (`src/`)

| Module            | Responsibility                                                                 |
| ----------------- | ------------------------------------------------------------------------------ |
| `index.ts`        | Entry point. The script installs the features on the Slack client host only.   |
| `config.ts`       | Reads the configuration that Rust defines before the bundle                    |
| `slack-dom.ts`    | Slack DOM selectors and URL checks                                             |
| `notification.ts` | Replacement of `Notification`, and dispatch of clicks                          |
| `title-bar.ts`    | Drag region on the top bar of Slack, and the inset for the traffic lights      |
| `request-gate.ts` | Limits the first requests to a Slack host that has not answered for 10 seconds |
| `ipc.ts`          | Wrapper for the command `notify`                                               |

## Title bar (macOS)

Tlack creates the main window with `TitleBarStyle::Overlay` and a hidden title.
Windows and Linux use the standard title bar.

- **Height:** `toolbar.rs` adds an empty `NSToolbar` with the unified compact style. The title bar becomes 40 points high, which is the height of the top bar of Slack.
- **Traffic lights:** AppKit places the traffic lights at x = 12, at the vertical center of the title bar.
- **Clicks:** The toolbar has no items, so clicks in the title bar reach the Slack page.
- **No `traffic_light_position`:** Tlack does not use the function of Tauri, because macOS 26 moves the buttons back to the default position after every resize.

The injected script and the window work together:

- **Drag region:** `title-bar.ts` finds the top bar and sets `data-tauri-drag-region="deep"`. The built-in script `drag.js` of Tauri then starts a window drag from any non-interactive element in the top bar. A double-click zooms the window.
- **Search for the top bar:** The top bar is `[data-qa="top-nav"]`, `.p-ia4_top_nav`, or a toolbar along the top edge of the viewport.
- **Changes of the page:** A `MutationObserver` marks the top bar again when Slack renders the top bar again.
- **Space for the traffic lights:** A style sheet sets the spacer of Slack for native controls (`.p-ia4_top_nav__native_ui_spacer`) to 76 pixels. The width contains the traffic lights with their inset, so the traffic lights never cover the controls of Slack.
- **Other pages:** On pages other than the Slack client, `on_page_load` switches the window to `TitleBarStyle::Visible` and removes the toolbar. Sign-in and single sign-on pages have no top bar that can move the window.

## Notifications

WKWebView has no web Notification API, so Tlack replaces the API in the page:

```mermaid
sequenceDiagram
    participant Slack as Scripts of Slack
    participant Script as notification.ts
    participant Rust as notification.rs
    participant System as Operating system
    Slack->>Script: new Notification()
    Script->>Rust: notify with a page identifier
    Rust->>Rust: Validate the request, and assign a native identifier
    Rust->>System: Show the notification
    System->>Rust: Click with the native identifier (on_action)
    Rust->>Script: __tlackNotificationClick(pageId)
    Script->>Slack: click event
```

- **Validation:** Rust removes control characters and limits the length of the text.
- **Click target:** Rust remembers the page identifier as the click target. After a click, Rust shows the main window and evaluates `window.__tlackNotificationClick(pageId)`.
- **Sound:** The native notification is silent, because Slack plays its own sound in the page.
- **Identifiers:** Native identifiers are independent of page identifiers. A page load forgets the click targets of the previous page, so a click on an old notification only shows the window.
- **Other replacements:** The script also replaces `ServiceWorkerRegistration.prototype.showNotification` and the permission query for `notifications`.

## Slack links

Other applications open `slack://` links, and Tlack treats each link as untrusted input.
Slack documents the [forms of the links](https://docs.slack.dev/interactivity/deep-linking).

```mermaid
flowchart TD
    mac["macOS sends RunEvent::Opened"]
    linux["Linux starts Tlack with the link as an argument"]
    single["The single-instance plugin sends the argument to a running Tlack"]
    receive["deep_link.rs receives the link"]
    check{"Does client_url_for_link in slack.rs accept the link?"}
    current{"Does the main window already show the page?"}
    load["The main window loads the page"]
    show["Tlack only shows the main window"]
    mac --> receive
    linux --> single --> receive
    linux -- "Tlack does not run" --> receive
    receive --> check
    check -- Yes --> current
    check -- No --> show
    current -- Yes --> show
    current -- No --> load
```

- **Accepted links:** `client_url_for_link` accepts only the documented forms, and identifiers of uppercase letters and digits. The function builds the page URL from the identifiers and checks that the URL is a page of the web client.
- **Current page:** If the main window already shows the page of a link, Tlack does not load the page again. A load ends unfinished uploads and recordings.
- **Unverified forms:** Nobody has verified with the real Slack that the forms `user`, `file`, and `app` open the correct page.
- **Start:** macOS can send a link before the setup creates the main window. `StartupPage` keeps the page until the window exists.
- **Closed main window:** On Linux, a pop-up window keeps Tlack running after the user closes the main window. A link then creates the main window again.
- **Log:** The log never contains a link, because a link that signs in contains a token.
- **Links in the Slack page:** `navigation.rs` denies `slack://` navigations of the page itself.

### Application for the links

`link_handler.rs` changes the application for the links only after a click on the menu item. The tests replace the setting of the system.

| System  | Declaration                                                  | Change by the menu item                                                                                                    |
| ------- | ------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------- |
| macOS   | `CFBundleURLTypes` in `Info.plist` with the rank `Alternate` | `NSWorkspace` sets the default application to Tlack or to the official Slack app.                                          |
| Linux   | None in the packages                                         | The deep-link plugin writes a desktop entry of the user and selects the entry with `xdg-mime`, or removes Tlack from both. |
| Windows | None                                                         | None                                                                                                                       |

- **Rank on macOS:** A declaration with the rank `Alternate` does not outrank a declaration without a rank, such as the declaration of the official Slack app. The installation or an update of Tlack therefore does not change the default application.
- **Source of the fact about the rank:** A measurement on macOS 26.7.5 shows the behavior. Apple documents the rank for file types only.
- **Missing Slack app on macOS:** Tlack returns the links only to the official Slack app. If macOS cannot find the Slack app, Tlack shows an error and keeps the links.
- **Check mark:** The system keeps the setting, so Tlack never stores the setting. Tlack reads the setting at the start, after a click on the menu item, and when the main window gets the focus.
- **Threads on Linux:** Each access to the setting starts `xdg-mime`, which would block the main thread. The accesses run one at a time on another thread.
- **Start on Linux:** Tlack updates the registration at the start, but only if the user selected Tlack before. After the user moves the AppImage, one start therefore corrects the path in the desktop entry.
- **Release on Linux:** The file `~/.local/share/applications/tlack-handler.desktop` remains without the scheme, and has no effect on the links.
- **Reason for no support on Windows:** The registry holds one command for each scheme and user. Tlack would overwrite the command of the Slack app.

> [!IMPORTANT]
> Do not add the scheme to `plugins.deep-link` in `tauri.conf.json`. The Windows installer would then register Tlack without a question to the user.

## Request gate

After the start, and after a pause, Slack sends about ten API requests at the same moment over a new HTTP/2 connection.

- **Problem:** In WKWebView, some of the requests sometimes never get a response. Slack waits for the requests, so the page stays empty.
- **Connection:** The connection itself works. A request that starts a moment later gets its response.

`request-gate.ts` avoids the simultaneous start. The module replaces `open`, `send`, and `abort` of `XMLHttpRequest`, which Slack uses for its API:

1. The first request to a host that has not answered for 10 seconds starts immediately.
2. The gate holds the other requests to the host until the first request gets a response, fails, or takes longer than 3 seconds.
3. While the host answers, all requests start immediately.

- **Requests without a change:** Synchronous requests and requests to other sites pass without a change.
- **Aborted requests:** If Slack aborts a held request, the gate starts and aborts the native request. Slack then gets the same events as without the gate.

The network log of macOS showed the effect at the start of the app:

| Gate         | Starts | Starts with requests without a response |
| ------------ | ------ | --------------------------------------- |
| Without gate | 17     | 7                                       |
| With gate    | 22     | 0                                       |

<details>
<summary>Conditions of the measurement</summary>

- **Mac:** One Mac with macOS 26
- **Browsers:** Safari had the same problem on the Mac, and Chrome did not.
- **Unknown cause:** The measurement does not show whether WebKit, macOS, or a proxy on the network loses the requests.

</details>

## Slack-specific details

| Detail               | Value                                                                                                                                                                         | Where           |
| -------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------- |
| User agent           | Safari 26 on macOS and Linux, because Slack rejects the default user agent of WKWebView                                                                                       | `user_agent.rs` |
| Top bar              | `[data-qa="top-nav"]`, `.p-ia4_top_nav`, 40 pixels high                                                                                                                       | `slack-dom.ts`  |
| Traffic light spacer | `.p-ia4_top_nav__native_ui_spacer`                                                                                                                                            | `slack-dom.ts`  |
| Unread count         | The segment `N new items` of the title, or the older prefixes `(N)` and `*`                                                                                                   | `title.rs`      |
| File drops           | Tlack disables the native handler for drag and drop, so that drops reach Slack.                                                                                               | `window.rs`     |
| API requests         | `XMLHttpRequest` to hosts below `.slack.com`                                                                                                                                  | `slack-dom.ts`  |
| Pop-ups              | `window.open` with a size opens an in-app window that keeps `window.opener`.                                                                                                  | `navigation.rs` |
| Pages of links       | `/client/<team>/<channel, person, or app>` and `/client/<team>/unified-files/file/<file>`, from the routes in the public script of the web client                             | `slack.rs`      |
| Sign-in pages        | `/ssb`, `/signin`, `/workspace-signin`, and `/get-started` on `slack.com`. The pages open in the main window when Slack requests a new window, such as for another workspace. | `slack.rs`      |

## Manual verification

WebDriver does not support macOS, so a person verifies the app on macOS before every release.

> [!IMPORTANT]
> Use the nightly build or another bundled build (`bun tauri build`), not `bun tauri dev`. The two builds decide differently [which pages are local content](#keep-the-slack-page-remote).

### Verify the sign-in and the window

| Action                                                                       | Expected result                                                                 |
| ---------------------------------------------------------------------------- | ------------------------------------------------------------------------------- |
| Start Tlack without a signed-in session.                                     | The sign-in page of Slack appears with the standard title bar.                  |
| Sign in.                                                                     | The traffic lights sit in the top bar of Slack, and cover no controls of Slack. |
| Drag the empty area of the top bar.                                          | The window moves.                                                               |
| Double-click the empty area of the top bar.                                  | The window zooms.                                                               |
| Use the buttons and the search field in the top bar.                         | The controls work.                                                              |
| Select **Add a workspace** in the workspace menu.                            | The sign-in page of Slack opens in the Tlack window, not in the browser.        |
| Sign in to the second workspace.                                             | The workspace menu lists both workspaces.                                       |
| Switch between the two workspaces, also as the first action after the start. | The other workspace appears without a stop.                                     |
| Press <kbd>⌘W</kbd>, and click the Dock icon.                                | The window disappears, and appears again.                                       |
| Start Tlack again while Tlack runs.                                          | The existing window appears.                                                    |

### Verify the notifications, links, and files

| Action                                      | Expected result                                                                        |
| ------------------------------------------- | -------------------------------------------------------------------------------------- |
| Send a direct message from another account. | A native notification appears. A click on the notification opens the conversation.     |
| Read the unread messages.                   | The Dock icon shows the unread count before, and no count after you read the messages. |
| Click a link in a message.                  | The link opens in the default browser.                                                 |
| Download a file.                            | The file is in the download folder. A click on the notification reveals the file.      |
| Drop a file on a conversation.              | Slack uploads the file.                                                                |

### Verify the menu

| Action                                                                               | Expected result                                                                                                                          |
| ------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------- |
| Press <kbd>⌘=</kbd>, <kbd>⌘-</kbd>, and <kbd>⌘0</kbd>, and restart Tlack.            | The zoom changes, and stays the same after the restart.                                                                                  |
| Press <kbd>⌘R</kbd>.                                                                 | The page loads again.                                                                                                                    |
| Press <kbd>⌘[</kbd> and <kbd>⌘]</kbd>.                                               | The page goes back and forward in the history.                                                                                           |
| Select **Tlack** > **Check for Updates…**, also after **Window** > **Close Window**. | A sheet on the main window reports the latest version. A build without the version of a published build offers the last release instead. |
| Select **Tlack** > **Start at Login**.                                               | The login items of the System Settings contain Tlack, and Tlack starts at the next login.                                                |
| Remove Tlack from the login items, and return to the window.                         | The command has no check mark.                                                                                                           |

### Verify the Slack links

Open a link with `open 'slack://channel?team=<team>&id=<channel>'` in a terminal. Before the installation of Tlack, the official Slack app must be the default application for the links.

| Action                                                                     | Expected result                                                              |
| -------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| Install or update Tlack, and open the link without a click on the command. | The official Slack app opens the link.                                       |
| Select **Tlack** > **Open Slack Links in Tlack**.                          | The command has a check mark.                                                |
| Open the link while Tlack runs, and again after you quit Tlack.            | Tlack shows the channel both times.                                          |
| Open links with the forms `user`, `file`, and `app`.                       | Tlack shows the direct message, the file, and the conversation with the app. |
| Start an upload, and open a link to the current page.                      | The window comes to the front, and the upload continues.                     |
| Open a link to another page.                                               | The window loads the page of the link.                                       |
| Select the command again, and open the link.                               | The command has no check mark, and the official Slack app opens the link.    |
