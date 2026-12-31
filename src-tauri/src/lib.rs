//! Tlack: a Slack desktop client built with Tauri.
//!
//! The main window loads the Slack web client from `https://app.slack.com`. An initialization
//! script (built from `src/` in the repository root) integrates the page with the desktop:
//! notifications, and on macOS a title bar that merges with the Slack top bar. See
//! `docs/architecture.md` for the design.

mod deep_link;
mod dialog;
mod download;
mod error;
mod inject;
#[cfg(test)]
mod ipc_acl_tests;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod link_handler;
#[cfg(target_os = "macos")]
mod login_item;
mod menu;
mod navigation;
mod notification;
mod permissions;
mod settings;
mod slack;
mod title;
#[cfg(target_os = "macos")]
mod toolbar;
mod updater;
mod user_agent;
mod version;
mod window;
mod zoom;

use std::sync::Arc;

use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_log::{Target, TargetKind};
use tauri_plugin_window_state::StateFlags;

use crate::deep_link::StartupPage;
use crate::download::Downloads;
use crate::notification::{Notifier, PluginSink};
use crate::settings::{SETTINGS_FILE_NAME, SettingsStore};

/// Name of the application that users see. Keep it equal to `productName` in `tauri.conf.json`,
/// which names the bundle and the macOS application menu. Identifiers keep the lowercase `tlack`.
pub(crate) const APP_NAME: &str = "Tlack";

/// Window properties that persist across launches. Visibility is not restored: the main window
/// always opens visible.
const PERSISTED_WINDOW_STATE: StateFlags = StateFlags::SIZE
    .union(StateFlags::POSITION)
    .union(StateFlags::MAXIMIZED)
    .union(StateFlags::FULLSCREEN);

/// Least severe log level that the application records.
const LOG_LEVEL: log::LevelFilter = log::LevelFilter::Info;

/// Registers the commands of the application. The IPC tests share this function, so that they
/// test the same command set as the application.
fn register_commands<R: Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![notification::notify])
}

/// Creates the application state and the main window.
fn setup<R: Runtime>(app: &AppHandle<R>) -> error::Result<()> {
    app.manage(Notifier::new(Arc::new(PluginSink::new(app.clone()))));
    app.manage(Downloads::default());
    let settings = SettingsStore::load(app.path().app_config_dir()?.join(SETTINGS_FILE_NAME));
    let zoom = settings.get().zoom();
    app.manage(settings);
    notification::listen_for_clicks(app)?;
    let links =
        deep_link::links_in(std::env::args_os().filter_map(|argument| argument.into_string().ok()));
    if !links.is_empty() {
        deep_link::open(app, &links);
    }
    let startup = app.state::<StartupPage>();
    let page = match startup.take() {
        Some(page) => page,
        None => slack::CLIENT_URL.parse()?,
    };
    window::create_main_window(app, zoom, page)?;
    if let Some(page) = startup.finish() {
        window::show_page(app, Some(page));
    }
    #[cfg(target_os = "macos")]
    menu::sync_open_slack_links(app);
    #[cfg(target_os = "linux")]
    menu::refresh_open_slack_links(app);
    updater::check_on_startup(app);
    Ok(())
}

/// Handles events of the running application: a click on the Dock icon shows the main window
/// after the user closed (hid) it, and macOS sends the `slack://` links of other applications.
/// Other platforms need no event handling.
#[cfg(target_os = "macos")]
fn handle_run_event<R: Runtime>(app: &AppHandle<R>, event: &tauri::RunEvent) {
    match event {
        tauri::RunEvent::Reopen { .. } => {
            window::show_main_window(app);
        }
        tauri::RunEvent::Opened { urls } => deep_link::open(app, urls),
        _ => {}
    }
}

/// Runs the application.
///
/// # Panics
///
/// Panics when the application cannot start, for example when the main window cannot be
/// created. There is nothing to show the error in at that point.
#[expect(
    clippy::expect_used,
    reason = "the application cannot run without its runtime"
)]
pub fn run() {
    // The single-instance plugin must be the first plugin: a second launch exits before the
    // other plugins start. It sends its arguments, which can contain a `slack://` link.
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            deep_link::open(app, &deep_link::links_in(args));
        }))
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(LOG_LEVEL)
                .targets([
                    Target::new(TargetKind::Stdout),
                    Target::new(TargetKind::LogDir { file_name: None }),
                ])
                .build(),
        )
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(PERSISTED_WINDOW_STATE)
                .with_filter(|label| label == window::MAIN_WINDOW_LABEL)
                .build(),
        )
        .plugin(tauri_plugin_notification::init())
        // The opener plugin's link handler script would run in the Slack page; tlack opens links
        // from Rust instead.
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        // macOS can deliver a link before `setup`, so the state must exist before it.
        .manage(StartupPage::default())
        .menu(menu::build_menu)
        .on_menu_event(|app, event| menu::handle_menu_event(app, &event))
        .setup(|app| Ok(setup(app.handle())?));
    // Without a configuration, the plugin registers nothing until the user asks for it.
    #[cfg(target_os = "linux")]
    let builder = builder.plugin(tauri_plugin_deep_link::init());
    let app = register_commands(builder)
        .build(tauri::generate_context!())
        .expect("failed to start Tlack");
    #[cfg(target_os = "macos")]
    app.run(|app, event| handle_run_event(app, &event));
    #[cfg(not(target_os = "macos"))]
    app.run(|_, _| {});
}
