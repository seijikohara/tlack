# tlack design

Status: approved on 2026-12-17.

## Intent

tlack is a desktop client for Slack built with Tauri 2. It loads the Slack web client
(`https://app.slack.com/client`) directly in the system webview and behaves like a native
application. As in the official Slack desktop application, the title bar is integrated into the
Slack top bar.

## Goals

- Load the Slack web client as-is. tlack does not reimplement Slack features.
- On macOS, integrate the title bar into the page: the traffic lights overlay the Slack top bar,
  and the empty area of the top bar drags the window.
- Behave like a native application: native notifications, an unread badge on the Dock icon, an
  application menu, window state persistence, a single instance, external links in the default
  browser, and downloads to the Downloads folder.
- Keep the attack surface minimal: the remote page can call only a small, validated set of
  commands.
- Publish signed update artifacts through GitHub Releases and update in place with
  tauri-plugin-updater.

## Non-goals

- Integrated title bars on Windows and Linux. These platforms use the native title bar.
- Slack's private desktop APIs.
- `slack://` deep links. The official desktop application owns the scheme.
- Code signing and notarization with an Apple Developer ID.
- Mobile targets.
- Separate profiles for multiple workspaces.
- Pop-out windows for huddles.

## Anti-goals

- Impersonating Slack: the product name and the icon do not use Slack's name or logo.
- Granting the remote page access to the file system, the shell, or arbitrary URLs.

## Constraints

| Item                | Decision                                                                                                |
| ------------------- | ------------------------------------------------------------------------------------------------------- |
| Platforms           | macOS first (verified on device). Windows and Linux build and pass tests in CI.                         |
| Rust                | 1.100.1 pinned in `rust-toolchain.toml`, edition 2024                                                   |
| Tauri               | 2.13.1 (3.0 is alpha)                                                                                   |
| Plugins             | notification 2.8, window-state 2.5, single-instance 2.5, opener 2.7, log 2.10, updater 2.14, dialog 2.9 |
| JavaScript tooling  | Bun built-ins only: `bun fmt`, `bun check`, `bun test`, `bun build`, `bun audit`                        |
| Repository language | English technical writing                                                                               |

## Approaches considered

| Approach                                                                                               | Trade-off                                                                                                     | Decision                              |
| ------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------- | ------------------------------------- |
| A. One webview that loads Slack, with an injected script that marks the Slack top bar as a drag region | Matches the official application. Depends on the Slack DOM for the drag region only.                          | Chosen                                |
| B. A local title bar webview above a Slack webview (multi-webview)                                     | No Slack DOM dependency, but the title bar is a separate strip, not integrated. Needs the `unstable` feature. | Rejected                              |
| C. Native title bar on every page                                                                      | No integration.                                                                                               | Rejected (kept for Windows and Linux) |

## Security model

The Slack page is remote content that tlack does not control. Tauri exposes
`window.__TAURI_INTERNALS__` to every script in the main frame, so every permission granted to the
Slack origin is callable by any script on that origin.

- The capability `slack-remote` sets `"local": false`, `windows: ["main"]`, and
  `remote.urls: ["https://app.slack.com"]`. The origin-only pattern has the same meaning under the
  URLPattern matcher of Tauri 2 and the glob matcher of Tauri 3.
- The capability grants three permissions:
  - `allow-notify`: the application command that shows a native notification. `build.rs` declares
    it with `AppManifest::commands`.
  - `core:window:allow-start-dragging` and `core:window:allow-internal-toggle-maximize`: used by
    Tauri's built-in `drag.js`.
- Features that do not need page data run in Rust without IPC: the badge and the window title
  (`on_document_title_changed`), zoom (menu items call `set_zoom`), and update checks
  (`UpdaterExt`).
- The opener plugin runs with `open_js_links_on_click(false)`. Rust opens external links from
  `on_new_window`.
- Rust validates every command input: length limits and removal of control characters.

## Title bar integration (macOS)

- `setup` creates the main window with `WebviewWindowBuilder` and `WebviewUrl::External`. The
  builder sets `title_bar_style(Overlay)`, `hidden_title(true)`, and `traffic_light_position(..)`.
  Tauri 2.13 has no runtime setter for the traffic light position, so the position is fixed at
  build time.
- The title bar style follows the URL. The Slack client (`https://app.slack.com/client...`) uses
  `Overlay`. Other pages, such as sign-in and single sign-on pages, use `Visible`. `on_page_load`
  decides the style with a pure function and calls `set_title_bar_style`. Pages without the Slack
  top bar therefore keep a draggable native title bar, and the traffic lights do not cover their
  content.
- The injected script sets `data-tauri-drag-region="deep"` on the Slack top bar. Tauri's `drag.js`
  then drags the window from the empty area, skips buttons, links, and inputs, and maximizes on a
  double click. The script finds the top bar by candidate selectors and by geometry (top edge at
  0, height within a range, width at least half of the viewport). A `MutationObserver` reapplies
  the attribute when Slack re-renders.

## Components

### Rust (`src-tauri/src/`)

| Module                   | Responsibility                                                                                               |
| ------------------------ | ------------------------------------------------------------------------------------------------------------ |
| `main.rs`, `lib.rs`      | `run()`, plugin registration (single-instance first), `configure()` for commands and state (reused by tests) |
| `slack.rs`               | Slack URL and host constants, client URL detection                                                           |
| `navigation.rs`          | Pure policy for `on_navigation` and `on_new_window`: open in the app, open in the browser, or deny           |
| `window.rs`              | Main window creation, title bar style switching, hide on close (macOS), show on Dock click                   |
| `title.rs`               | Parse the page title into an unread state and apply it to the Dock badge and the window title                |
| `notification.rs`        | `notify` command, input validation, a replaceable notification sink, click handling                          |
| `download.rs`            | `on_download` handler (macOS cancels downloads without one), completion notifications                        |
| `menu.rs`                | Application menu (App, Edit, View, History, Window, Help) and its events                                     |
| `zoom.rs`, `settings.rs` | Zoom range and steps, persistence in `app_config_dir/settings.json`                                          |
| `user_agent.rs`          | Safari-compatible user agent for WKWebView on macOS                                                          |
| `permissions.rs`         | `on_permission_request` policy: allow microphone, camera, and display capture on Slack hosts                 |
| `inject.rs`              | Build the initialization script from the bundled script and a configuration prelude                          |
| `updater.rs`             | Update checks at startup (release builds) and from the menu, with a confirmation dialog                      |
| `error.rs`               | `thiserror` error type that serializes for command results                                                   |

Navigation policy:

- `on_new_window` loads the Slack client and Slack's sign-in pages (`/ssb`, `/signin`,
  `/workspace-signin`, `/get-started` on `slack.com` and its subdomains) in the main window: Slack
  opens its sign-in pages in a new window to add a workspace, and the default browser shares no
  cookies with tlack. Otherwise it creates an in-app pop-up window when the request has a size,
  and opens `http` and `https` URLs in the default browser and returns `Deny`.
- `on_navigation` allows `https`, `about`, `blob`, and `data` in the app, opens `mailto` and `tel`
  externally, and denies other schemes. Sub-frame navigations also reach this handler, so the
  policy does not restrict `https` by host.

Notifications:

- The injected script replaces `window.Notification` and calls `notify`.
- Rust shows the notification with the notification plugin. The plugin's `on_action` (2.6.0 and
  later) reports clicks. On a click, Rust focuses the window and dispatches a `click` event to the
  page's notification object through `eval`, so Slack opens the conversation.

### Injected script (`src/`, TypeScript)

| File              | Responsibility                                                                         |
| ----------------- | -------------------------------------------------------------------------------------- |
| `index.ts`        | Entry point. Prevents double initialization and enables features on Slack hosts only.  |
| `config.ts`       | Reads the configuration prelude written by Rust                                        |
| `notification.ts` | `Notification` replacement (`permission` is `granted`, both `requestPermission` forms) |
| `title-bar.ts`    | Finds the top bar and sets the drag region attribute (macOS only)                      |
| `slack-dom.ts`    | Every Slack DOM selector in one place                                                  |
| `ipc.ts`          | Wrapper around `invoke` from `@tauri-apps/api/core`                                    |

`bun build --target=browser --format=iife --minify` writes `dist/tlack-inject.js`. Rust embeds the
file with `include_str!`. `build.rs` stops with an instruction to run `bun run build` when the file
is missing.

## Slack-specific details

Slack DOM dependencies live in `src/slack-dom.ts` and `src-tauri/src/slack.rs` only. When the DOM
changes and the top bar cannot be found, only dragging from the top bar stops working.

| Topic          | Decision                                                                                                                                                                                                                                                                                                                                                                   | Evidence                                                                       |
| -------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| User agent     | Slack rejects the default WKWebView user agent ("We are no longer supporting this browser"). A Safari user agent needs `Version/26` or later and a `Safari/` token. tlack sets `... AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15` on macOS and Linux, and keeps the WebView2 default (Edge) on Windows.                                           | Measured with unauthenticated requests to `app.slack.com/client` on 2026-12-17 |
| Top bar        | `[data-qa="top-nav"]` (class `p-ia4_top_nav`), 40 px high. Slack reserves `.p-ia4_top_nav__native_ui_spacer` (76 px in the desktop application) for the traffic lights. tlack sets the spacer width to 76 px and places the traffic lights at x = 12.                                                                                                                      | Slack's public stylesheet                                                      |
| Unread state   | The page title has the form `<view> - <team> - N new items - Slack`. tlack reads `N new item(s)` and a leading `(N)` as a count, and a leading `*`, `•`, or `●` as unread without a count.                                                                                                                                                                                 | Third-party analysis of the Slack client; verified on device                   |
| Notifications  | WKWebView does not back the web `Notification` API, and wry has no polyfill. The injected script replaces `Notification`, `ServiceWorkerRegistration.prototype.showNotification`, and the `notifications` result of `navigator.permissions.query`.                                                                                                                         | wry source, Apple Developer Forums                                             |
| File drop      | Tauri's drag-and-drop handler blocks HTML5 drops. tlack disables it so files can be dropped into Slack.                                                                                                                                                                                                                                                                    | wry source                                                                     |
| Pop-up windows | `window.open` calls with a size (OAuth, integrations) need a real window that keeps `window.opener`. `on_new_window` creates an in-app pop-up window (`NewWindowResponse::Create` with `window_features`) when the request has a size, loads Slack's sign-in pages in the main window, and opens other URLs in the default browser. Pop-up windows get no IPC permissions. | Tauri `on_new_window` documentation, Ferdium                                   |
| Huddles        | Slack supports huddles in Chrome and Firefox only. tlack does not enable them, but keeps microphone and camera access for audio and video clips.                                                                                                                                                                                                                           | Slack Help Center                                                              |

## Testing

| Layer                | Tool                                               | Scope                                                                                    |
| -------------------- | -------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| Rust unit            | `cargo test`                                       | Pure functions: navigation policy, title parsing, user agent, validation, zoom, settings |
| Rust IPC integration | `tauri::test` (`mock_builder`, `get_ipc_response`) | ACL: the Slack origin can call `notify`; other origins cannot                            |
| TypeScript unit      | `bun test` with `@happy-dom/global-registrator`    | Notification shim, top bar detection, configuration                                      |
| Manual               | `bun tauri build --debug` on macOS                 | Title bar, links, notifications, badge, downloads                                        |

WebDriver testing is out of scope: `tauri-driver` does not support macOS.

## Distribution

- `src-tauri/Cargo.toml` is the single source of truth for the application version.
  `tauri.conf.json` does not set `version`.
- `release.yml` runs on `v*` tags. tauri-action v1 builds macOS (aarch64 and x86_64), Windows, and
  Linux, uploads signed updater artifacts and `latest.json`, and creates a draft release. The
  maintainer publishes the draft, which makes it the update target.
- The updater signing key lives outside the repository (`~/.tauri/tlack.key`). The public key is
  in `tauri.conf.json`. The private key is stored in the `TAURI_SIGNING_PRIVATE_KEY` repository
  secret.
