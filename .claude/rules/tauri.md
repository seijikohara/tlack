---
paths:
  - "src-tauri/**"
---

# Tauri

## Remote content

- The main window shows `https://app.slack.com`, which is remote content. Treat every script on it, including third-party scripts that Slack loads, as untrusted.
- `window.__TAURI_INTERNALS__.invoke` is visible to every script on the page. The `slack-remote` capability is the only thing that limits what the page can do.
- Pop-up windows (`popup-*`) and other origins get no capability and therefore no IPC.
- Do not set `build.devUrl`, and do not set `build.frontendDist` to a URL. Tauri treats pages under those URLs as local, so the Slack page would lose the `slack-remote` capability. `cargo test` reads `devUrl` only and cannot show it; `the_configuration_declares_no_remote_frontend` in `src/ipc_acl_tests.rs` checks the configuration.

## Adding a command

Add a command only when Rust cannot do the work on its own. Prefer Rust-side hooks such as `on_document_title_changed`, `on_page_load`, and menu events.

1. Write the command in the module that owns the feature and validate every argument in Rust.
2. Register it in `register_commands` in `lib.rs`.
3. Add its name to `APP_COMMANDS` in `build.rs`, which generates the `allow-<command>` permission.
4. Grant the permission in `capabilities/slack-remote.json` and explain why in the capability description.
5. Add IPC tests in `src/ipc_acl_tests.rs`: the Slack client may call the command, and other origins and windows may not.

## Plugins

- Register `tauri-plugin-single-instance` first.
- A plugin that injects a script into every page runs that script in the Slack page. Check `js_init_script` in the plugin source before adding a plugin. The opener plugin runs with `open_js_links_on_click(false)` for this reason.
- Grant a plugin permission to the Slack page only when the plugin's own script needs it; see `notification:allow-is-permission-granted`.

## Windows and configuration

- Create windows in Rust (`window.rs`). `tauri.conf.json` declares no windows.
- Keep the version `0.0.0` in `src-tauri/Cargo.toml`. The workflows pass the version of a published build to `tauri build`.
- Show a version to the user only through `display_version` in `version.rs`.
- Keep the macOS title bar settings that only the builder can set (`title_bar_style`, `hidden_title`) in `create_main_window`.
- Do not use `traffic_light_position`: macOS 26 moves the buttons back after every resize. The empty toolbar in `toolbar.rs` places them instead.
- Avoid APIs that Tauri 3 removes or renames when an alternative exists in Tauri 2.
