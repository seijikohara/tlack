# Architecture

This document is for developers who change Tlack. For the build and the branches, read [CONTRIBUTING](../CONTRIBUTING.md).

Tlack has two parts:

- A Rust application (`src-tauri/`) that owns the windows, the menu, notifications, downloads, settings, and updates.
- A TypeScript initialization script (`src/`) that Rust injects into the Slack page of the main window. `bun build` bundles it into `dist/tlack-inject.js`, and `src-tauri/src/inject.rs` embeds the bundle with `include_str!`.

## Security model

The main window loads `https://app.slack.com/client`, which is remote content. Tlack treats every script on the page as untrusted, including third-party scripts that Slack loads: `window.__TAURI_INTERNALS__.invoke` is visible to all of them.

The capability `src-tauri/capabilities/slack-remote.json` is the only grant of IPC access:

| Setting                                      | Value                       | Reason                                                                                                                         |
| -------------------------------------------- | --------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `local`                                      | `false`                     | Tlack serves no local pages.                                                                                                   |
| `windows`                                    | `["main"]`                  | Pop-up windows get no IPC.                                                                                                     |
| `remote.urls`                                | `["https://app.slack.com"]` | Sign-in pages, identity providers, and other origins get no IPC.                                                               |
| `allow-notify`                               | granted                     | The page's notifications must reach Rust.                                                                                      |
| `core:window:allow-start-dragging`           | granted                     | Tauri's `drag.js` starts a window drag from the top bar.                                                                       |
| `core:window:allow-internal-toggle-maximize` | granted                     | `drag.js` zooms the window on a double-click.                                                                                  |
| `notification:allow-is-permission-granted`   | granted                     | The notification plugin's own script queries the permission on every page load; without the grant the query fails in the page. |

`tauri.conf.json` sets neither `build.frontendDist` nor `build.devUrl`. Tauri treats every page under those URLs as the application's own local content, so a Slack URL there would take the Slack page out of the remote capability, and Tauri would reject every IPC call from it. Bundled builds read `build.frontendDist`, while `cargo test` and `bun tauri dev` read only `build.devUrl`, so the IPC tests cannot show the difference; `the_configuration_declares_no_remote_frontend` checks the configuration instead.

Everything else runs in Rust without IPC:

- The badge and the window title come from `on_document_title_changed`.
- Zoom, reload, history navigation, and the login item come from the menu.
- The updater checks, downloads, and installs in Rust.
- Links and pop-ups go through `on_navigation` and `on_new_window`.
- `slack://` links of other applications arrive as a system event or as an argument. See [Slack links](#slack-links).

`src-tauri/src/ipc_acl_tests.rs` tests the capability against the real configuration on the mock runtime.

## Modules

### Rust (`src-tauri/src/`)

| Module                   | Responsibility                                                                |
| ------------------------ | ----------------------------------------------------------------------------- |
| `lib.rs`                 | Plugin registration (single-instance first), commands, setup, and run events  |
| `window.rs`              | Main window, pop-up windows, title bar style switching, hide on close (macOS) |
| `toolbar.rs`             | Empty toolbar that centers the traffic lights in the Slack top bar (macOS)    |
| `navigation.rs`          | Navigation and new window policies (pure functions)                           |
| `slack.rs`               | Slack URLs and hosts, and the page that a `slack://` link names               |
| `deep_link.rs`           | Receives `slack://` links and opens their page in the main window             |
| `link_handler.rs`        | Application that the system opens `slack://` links with (macOS and Linux)     |
| `inject.rs`              | Initialization script: configuration prelude and the bundle                   |
| `notification.rs`        | `notify` command, validation, native notifications, click routing             |
| `download.rs`            | Download destinations and the finished notification                           |
| `title.rs`               | Unread state from the page title, badge updates                               |
| `permissions.rs`         | Media permission policy for Slack pages                                       |
| `menu.rs`                | Application menu and its actions                                              |
| `login_item.rs`          | Login item that starts Tlack at login; macOS keeps its state (macOS)          |
| `dialog.rs`              | Message dialogs as sheets on the main window                                  |
| `zoom.rs`, `settings.rs` | Zoom range and steps, settings persisted in `settings.json`                   |
| `user_agent.rs`          | Safari user agent for WebKit                                                  |
| `updater.rs`             | Update checks and installation                                                |
| `version.rs`             | The version in the form of the release tags                                   |
| `error.rs`               | Error type, serialized as a message for commands                              |

### TypeScript (`src/`)

| Module            | Responsibility                                                           |
| ----------------- | ------------------------------------------------------------------------ |
| `index.ts`        | Entry point; installs the features on the Slack client host only         |
| `config.ts`       | Reads the configuration that Rust defines before the bundle              |
| `slack-dom.ts`    | Slack DOM selectors and URL checks                                       |
| `notification.ts` | `Notification` replacement and click dispatch                            |
| `title-bar.ts`    | Drag region on the Slack top bar and the traffic light inset             |
| `request-gate.ts` | Limits the first requests to a Slack host that has not answered recently |
| `ipc.ts`          | `notify` command wrapper                                                 |

## Title bar (macOS)

The main window is created with `TitleBarStyle::Overlay` and a hidden title. `toolbar.rs` adds an empty `NSToolbar` with the unified compact style: the title bar becomes 40 points high, the height of the Slack top bar, and AppKit places the traffic lights at x = 12 and at its vertical center. The toolbar has no items, so clicks in the title bar reach the Slack page. Tauri's `traffic_light_position` is not used because macOS 26 moves the buttons back to the default position after every resize.

- `title-bar.ts` finds the top bar (`[data-qa="top-nav"]`, `.p-ia4_top_nav`, or a toolbar along the top edge of the viewport) and sets `data-tauri-drag-region="deep"`. Tauri's built-in `drag.js` then starts a window drag from any non-interactive element in the top bar and zooms the window on a double-click. A `MutationObserver` marks the top bar again when Slack re-renders it.
- A style sheet sets Slack's native UI spacer (`.p-ia4_top_nav__native_ui_spacer`) to 76 pixels, the width of the traffic lights with their inset, so the traffic lights never cover Slack controls.
- `on_page_load` switches the window to `TitleBarStyle::Visible` and removes the toolbar on pages other than the Slack client, such as sign-in and single sign-on pages, which have no top bar to drag by.

Windows and Linux use the standard title bar.

## Notifications

1. Slack creates a `Notification`. The replacement in `notification.ts` assigns a page identifier and calls `notify`.
2. Rust validates the request (control characters removed, length limits), assigns a native identifier, remembers the page identifier as the click target, and shows the notification through the notification plugin. The notification is silent: Slack plays its own sound in the page.
3. A click arrives through the plugin's `on_action` handler with the native identifier. Rust shows the main window and evaluates `window.__tlackNotificationClick(pageId)`, which fires the `click` event that Slack listens to.

Native identifiers are independent of page identifiers. A new page load forgets the click targets of the previous page, so a click on an old notification only shows the window.

WKWebView has no web Notification API, so the replacement is necessary on macOS. It also replaces `ServiceWorkerRegistration.prototype.showNotification` and the `notifications` permission query.

## Slack links

Other applications open `slack://` links, whose [forms Slack documents](https://docs.slack.dev/interactivity/deep-linking). A link is untrusted input.

1. `deep_link.rs` receives the link. macOS sends `RunEvent::Opened`. Linux starts Tlack with the link as an argument, and the single-instance plugin sends the argument to a running Tlack.
2. `client_url_for_link` in `slack.rs` accepts only the documented forms and identifiers of uppercase letters and digits. It builds the page URL from the identifiers and checks that the URL is a page of the web client.
3. The main window loads the page. A link that names no page only shows the window.

- **Start:** macOS can send a link before the setup creates the main window. `StartupPage` keeps the page until the window exists.
- **Log:** The log never contains a link, because a link that signs in contains a token.
- **Links in the Slack page:** `navigation.rs` denies `slack://` navigations of the page itself.

`link_handler.rs` changes the application for the links only after a click on the menu item. The tests replace the setting of the system.

| System  | Declaration                                                                                                                                                    | Change by the menu item                                                                                            |
| ------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| macOS   | `CFBundleURLTypes` in `Info.plist` with the rank `Alternate`, which asks macOS to prefer the official Slack app. Apple documents the rank for file types only. | `NSWorkspace` sets the default application to Tlack or to the official Slack app                                   |
| Linux   | None in the packages                                                                                                                                           | The deep-link plugin writes a desktop entry of the user and selects it with `xdg-mime`, or removes Tlack from both |
| Windows | None. The registry holds one command for each scheme and user, so Tlack would overwrite the command of the Slack app.                                          | None                                                                                                               |

Do not add the scheme to `plugins.deep-link` in `tauri.conf.json`: the Windows installer would then register Tlack without a question to the user.

## Request gate

After the start, and after a pause, Slack sends about ten API requests at the same moment over a new HTTP/2 connection.
In WKWebView, some of these requests sometimes never get a response. Slack waits for them, so the page stays empty.
The connection itself works: a request that starts a moment later gets its response.

`request-gate.ts` avoids the simultaneous start. It replaces `open`, `send`, and `abort` of `XMLHttpRequest`, which Slack uses for its API:

1. The first request to a host that has not answered for 10 seconds starts immediately.
2. The gate holds the other requests to this host until the first one gets a response, fails, or takes longer than 3 seconds.
3. While the host answers, all requests start immediately.

Synchronous requests and requests to other sites pass without a change.
If Slack aborts a held request, the gate starts and aborts the native request, so that Slack gets the usual events.

The network log of macOS showed the effect at the start of the app. Without the gate, 7 of 17 starts had requests without a response. With the gate, there were none in 22 starts.
These measurements come from one Mac on macOS 26. Safari had the same problem there, and Chrome did not. It is not known whether WebKit, macOS, or a proxy on the network loses the requests.

## Slack-specific details

| Detail               | Value                                                                                                                                                          | Where           |
| -------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------- |
| User agent           | Safari 26 on macOS and Linux; Slack rejects the default WKWebView user agent                                                                                   | `user_agent.rs` |
| Top bar              | `[data-qa="top-nav"]`, `.p-ia4_top_nav`, 40 pixels high                                                                                                        | `slack-dom.ts`  |
| Traffic light spacer | `.p-ia4_top_nav__native_ui_spacer`                                                                                                                             | `slack-dom.ts`  |
| Unread count         | `N new items` segment of the title; legacy `(N)` and `*` prefixes                                                                                              | `title.rs`      |
| File drops           | The native drag-and-drop handler is disabled so that drops reach Slack                                                                                         | `window.rs`     |
| API requests         | `XMLHttpRequest` to hosts below `.slack.com`                                                                                                                   | `slack-dom.ts`  |
| Pop-ups              | `window.open` with a size opens an in-app window that keeps `window.opener`                                                                                    | `navigation.rs` |
| Pages of links       | `/client/<team>/<channel, person, or app>` and `/client/<team>/unified-files/file/<file>`, from the routes in the public script of the web client              | `slack.rs`      |
| Sign-in pages        | `/ssb`, `/signin`, `/workspace-signin`, `/get-started` on `slack.com` open in the main window when Slack requests a new window, such as for adding a workspace | `slack.rs`      |

## Manual verification

WebDriver does not support macOS, so a person verifies these items on macOS before every release. Use the nightly build or another bundled build (`bun tauri build`), not `bun tauri dev`: the two decide differently which pages are local content (see [Security model](#security-model)).

1. Without a signed-in session, the Slack sign-in page shows with the standard title bar.
2. After signing in, the traffic lights sit in the Slack top bar without covering Slack controls.
3. Dragging the empty area of the top bar moves the window; double-clicking it zooms the window. Buttons and the search field in the top bar still work.
4. A direct message from another account shows a native notification; clicking it opens the conversation.
5. The Dock icon shows the unread count and clears it after reading.
6. A link in a message opens in the default browser.
7. **Add a workspace** in the workspace menu opens the Slack sign-in page in the Tlack window, not in the browser. After signing in, the workspace menu lists both workspaces.
8. Switching between two workspaces shows the other workspace without a stop, also as the first action after the start.
9. Downloading a file saves it to the download folder and shows a notification that reveals it.
10. Command-=, Command-minus, and Command-0 change the zoom, and the zoom persists after a restart.
11. Command-R reloads; Command-[ and Command-] navigate the history.
12. Command-W hides the window; clicking the Dock icon shows it again. Launching Tlack again shows the existing window.
13. Dropping a file on a conversation uploads it.
14. **Tlack > Check for Updates…** reports the latest version in a sheet on the main window, also after **Window > Close Window**. A build without the version of a published build offers the last release instead.
15. **Tlack > Start at Login** adds Tlack to the login items of System Settings, and Tlack starts at the next login. After you remove Tlack there and return to the window, the command has no check mark.
16. **Tlack > Open Slack Links in Tlack** shows a check mark. `open 'slack://channel?team=<team>&id=<channel>'` in a terminal then shows the channel, both while Tlack runs and after you quit it. The forms `user`, `file`, and `app` show the direct message, the file, and the conversation with the app.
17. A second click on the command removes the check mark, and the same link opens the official Slack app. Without a click on the command, a new installation of Tlack leaves the links with the official Slack app.
