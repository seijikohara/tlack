//! Application menu.
//!
//! The web client handles its own keyboard shortcuts. The menu adds what a browser would
//! otherwise provide: reload, zoom, and history navigation.

#[cfg(target_os = "macos")]
use tauri::menu::AboutMetadata;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use tauri::menu::CheckMenuItem;
use tauri::menu::{IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Manager, Runtime};
#[cfg(any(target_os = "macos", target_os = "linux"))]
use tauri_plugin_dialog::MessageDialogKind;
use tauri_plugin_opener::OpenerExt;

#[cfg(any(target_os = "macos", target_os = "linux"))]
use crate::dialog;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use crate::link_handler::{self, LinkHandler, SystemLinkHandler};
#[cfg(target_os = "macos")]
use crate::login_item;
use crate::settings::SettingsStore;
use crate::updater;
#[cfg(target_os = "macos")]
use crate::version::display_version;
use crate::window;
use crate::zoom::Zoom;

/// Identifiers of the custom menu items.
mod id {
    pub(super) const CHECK_FOR_UPDATES: &str = "check-for-updates";
    #[cfg(target_os = "macos")]
    pub(super) const START_AT_LOGIN: &str = "start-at-login";
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(super) const OPEN_SLACK_LINKS: &str = "open-slack-links";
    pub(super) const RELOAD: &str = "reload";
    pub(super) const ACTUAL_SIZE: &str = "actual-size";
    pub(super) const ZOOM_IN: &str = "zoom-in";
    pub(super) const ZOOM_OUT: &str = "zoom-out";
    pub(super) const BACK: &str = "back";
    pub(super) const FORWARD: &str = "forward";
    pub(super) const PROJECT_PAGE: &str = "project-page";
    #[cfg(debug_assertions)]
    pub(super) const DEVTOOLS: &str = "devtools";
}

/// Keyboard shortcuts of the custom menu items.
mod accelerator {
    pub(super) const RELOAD: &str = "CmdOrCtrl+R";
    pub(super) const ACTUAL_SIZE: &str = "CmdOrCtrl+0";
    pub(super) const ZOOM_IN: &str = "CmdOrCtrl+=";
    pub(super) const ZOOM_OUT: &str = "CmdOrCtrl+-";
    pub(super) const BACK: &str = "CmdOrCtrl+[";
    pub(super) const FORWARD: &str = "CmdOrCtrl+]";
    #[cfg(debug_assertions)]
    pub(super) const DEVTOOLS: &str = "Alt+CmdOrCtrl+I";
}

/// Text of the menu item that starts the application at login, and title of its error dialog.
#[cfg(target_os = "macos")]
const START_AT_LOGIN_TEXT: &str = "Start at Login";

/// Text of the menu item that makes Tlack open `slack://` links, and title of its error dialog.
#[cfg(any(target_os = "macos", target_os = "linux"))]
const OPEN_SLACK_LINKS_TEXT: &str = "Open Slack Links in Tlack";

/// Project page that the Help menu opens.
const PROJECT_URL: &str = "https://github.com/seijikohara/tlack";

/// Script that navigates back in the page history.
const HISTORY_BACK_SCRIPT: &str = "history.back();";

/// Script that navigates forward in the page history.
const HISTORY_FORWARD_SCRIPT: &str = "history.forward();";

/// Menu item that starts the application at login. The application state keeps it, so that its
/// check mark can follow the login item.
#[cfg(target_os = "macos")]
struct StartAtLoginItem<R: Runtime>(CheckMenuItem<R>);

/// Menu item that makes Tlack open `slack://` links. The application state keeps it, so that its
/// check mark can follow the setting of the system.
#[cfg(any(target_os = "macos", target_os = "linux"))]
struct OpenSlackLinksItem<R: Runtime>(CheckMenuItem<R>);

/// A change of the zoom factor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ZoomChange {
    Reset,
    In,
    Out,
}

impl ZoomChange {
    fn apply(self, zoom: Zoom) -> Zoom {
        match self {
            Self::Reset => Zoom::default(),
            Self::In => zoom.zoom_in(),
            Self::Out => zoom.zoom_out(),
        }
    }
}

/// What a custom menu item does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuAction {
    CheckForUpdates,
    #[cfg(target_os = "macos")]
    ToggleStartAtLogin,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    ToggleSlackLinks,
    Reload,
    Zoom(ZoomChange),
    Eval(&'static str),
    OpenProjectPage,
    #[cfg(debug_assertions)]
    OpenDevtools,
}

/// Maps a menu item identifier to its action. Returns `None` for predefined items.
fn action_for(menu_id: &str) -> Option<MenuAction> {
    Some(match menu_id {
        id::CHECK_FOR_UPDATES => MenuAction::CheckForUpdates,
        #[cfg(target_os = "macos")]
        id::START_AT_LOGIN => MenuAction::ToggleStartAtLogin,
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        id::OPEN_SLACK_LINKS => MenuAction::ToggleSlackLinks,
        id::RELOAD => MenuAction::Reload,
        id::ACTUAL_SIZE => MenuAction::Zoom(ZoomChange::Reset),
        id::ZOOM_IN => MenuAction::Zoom(ZoomChange::In),
        id::ZOOM_OUT => MenuAction::Zoom(ZoomChange::Out),
        id::BACK => MenuAction::Eval(HISTORY_BACK_SCRIPT),
        id::FORWARD => MenuAction::Eval(HISTORY_FORWARD_SCRIPT),
        id::PROJECT_PAGE => MenuAction::OpenProjectPage,
        #[cfg(debug_assertions)]
        id::DEVTOOLS => MenuAction::OpenDevtools,
        _ => return None,
    })
}

fn item<R: Runtime>(
    app: &AppHandle<R>,
    menu_id: &str,
    text: &str,
    shortcut: Option<&str>,
) -> tauri::Result<MenuItem<R>> {
    MenuItem::with_id(app, menu_id, text, true, shortcut)
}

/// Returns the version for the About panel, which reads everything else from the bundle.
#[cfg(target_os = "macos")]
fn about_metadata<R: Runtime>(app: &AppHandle<R>) -> AboutMetadata<'static> {
    AboutMetadata {
        version: Some(display_version(&app.package_info().version.to_string())),
        // Without this value, the panel repeats the version of the bundle in parentheses.
        short_version: Some(String::new()),
        ..AboutMetadata::default()
    }
}

/// Builds the application submenu (macOS) or the File submenu (Windows and Linux).
fn app_submenu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Submenu<R>> {
    let check_for_updates = item(app, id::CHECK_FOR_UPDATES, "Check for Updates…", None)?;
    #[cfg(target_os = "macos")]
    let start_at_login = CheckMenuItem::with_id(
        app,
        id::START_AT_LOGIN,
        START_AT_LOGIN_TEXT,
        true,
        login_item::is_enabled(),
        None::<&str>,
    )?;
    #[cfg(target_os = "macos")]
    app.manage(StartAtLoginItem(start_at_login.clone()));
    // `sync_open_slack_links` sets the check mark, because Tauri builds the menu before the plugin
    // that reads the setting on Linux.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    let open_slack_links = CheckMenuItem::with_id(
        app,
        id::OPEN_SLACK_LINKS,
        OPEN_SLACK_LINKS_TEXT,
        true,
        false,
        None::<&str>,
    )?;
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    app.manage(OpenSlackLinksItem(open_slack_links.clone()));
    #[cfg(target_os = "macos")]
    let submenu = Submenu::with_items(
        app,
        crate::APP_NAME,
        true,
        &[
            &PredefinedMenuItem::about(app, None, Some(about_metadata(app)))?,
            &check_for_updates,
            &start_at_login,
            &open_slack_links,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::services(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::quit(app, None)?,
        ],
    );
    #[cfg(not(target_os = "macos"))]
    let submenu = Submenu::with_items(
        app,
        "File",
        true,
        &[
            &check_for_updates,
            #[cfg(target_os = "linux")]
            &open_slack_links,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::quit(app, None)?,
        ],
    );
    submenu
}

fn edit_submenu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Submenu<R>> {
    Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::paste_and_match_style(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )
}

fn view_submenu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Submenu<R>> {
    let reload = item(app, id::RELOAD, "Reload", Some(accelerator::RELOAD))?;
    let view_separator = PredefinedMenuItem::separator(app)?;
    let actual_size = item(
        app,
        id::ACTUAL_SIZE,
        "Actual Size",
        Some(accelerator::ACTUAL_SIZE),
    )?;
    let zoom_in = item(app, id::ZOOM_IN, "Zoom In", Some(accelerator::ZOOM_IN))?;
    let zoom_out = item(app, id::ZOOM_OUT, "Zoom Out", Some(accelerator::ZOOM_OUT))?;
    let fullscreen_separator = PredefinedMenuItem::separator(app)?;
    let fullscreen = PredefinedMenuItem::fullscreen(app, None)?;
    #[cfg_attr(
        not(debug_assertions),
        expect(unused_mut, reason = "only debug builds add Developer Tools")
    )]
    let mut items: Vec<&dyn IsMenuItem<R>> = vec![
        &reload,
        &view_separator,
        &actual_size,
        &zoom_in,
        &zoom_out,
        &fullscreen_separator,
        &fullscreen,
    ];
    #[cfg(debug_assertions)]
    let devtools = item(
        app,
        id::DEVTOOLS,
        "Developer Tools",
        Some(accelerator::DEVTOOLS),
    )?;
    #[cfg(debug_assertions)]
    items.push(&devtools);
    Submenu::with_items(app, "View", true, &items)
}

fn history_submenu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Submenu<R>> {
    Submenu::with_items(
        app,
        "History",
        true,
        &[
            &item(app, id::BACK, "Back", Some(accelerator::BACK))?,
            &item(app, id::FORWARD, "Forward", Some(accelerator::FORWARD))?,
        ],
    )
}

fn window_submenu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Submenu<R>> {
    Submenu::with_items(
        app,
        "Window",
        true,
        &[
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::maximize(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::close_window(app, None)?,
        ],
    )
}

fn help_submenu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Submenu<R>> {
    Submenu::with_items(
        app,
        "Help",
        true,
        &[&item(
            app,
            id::PROJECT_PAGE,
            &format!("{} on GitHub", crate::APP_NAME),
            None,
        )?],
    )
}

/// Builds the application menu.
pub(crate) fn build_menu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    Menu::with_items(
        app,
        &[
            &app_submenu(app)?,
            &edit_submenu(app)?,
            &view_submenu(app)?,
            &history_submenu(app)?,
            &window_submenu(app)?,
            &help_submenu(app)?,
        ],
    )
}

/// Shows the current state of the login item in the menu. The user can change it in System Settings,
/// and a click on the menu item changes the check mark even if the login item stays the same.
#[cfg(target_os = "macos")]
pub(crate) fn sync_start_at_login<R: Runtime>(app: &AppHandle<R>) {
    let Some(item) = app.try_state::<StartAtLoginItem<R>>() else {
        return;
    };
    if let Err(error) = item.0.set_checked(login_item::is_enabled()) {
        log::warn!("failed to update the menu item of the login item: {error}");
    }
}

/// Turns the login item on or off, and reports a failure to the user.
#[cfg(target_os = "macos")]
fn toggle_start_at_login<R: Runtime>(app: &AppHandle<R>) {
    if let Err(error) = login_item::toggle() {
        log::warn!("failed to change the login item: {error}");
        dialog::show_message(
            app,
            START_AT_LOGIN_TEXT,
            &format!("macOS did not change the login item: {error}"),
            MessageDialogKind::Error,
        );
    }
    sync_start_at_login(app);
}

/// Returns the setting of the system for `slack://` links.
#[cfg(target_os = "macos")]
const fn system_link_handler<R: Runtime>(_app: &AppHandle<R>) -> SystemLinkHandler {
    SystemLinkHandler
}

/// Returns the setting of the system for `slack://` links.
#[cfg(target_os = "linux")]
const fn system_link_handler<R: Runtime>(app: &AppHandle<R>) -> SystemLinkHandler<'_, R> {
    SystemLinkHandler(app)
}

/// Shows in the menu whether the system opens `slack://` links with Tlack. Another application can
/// change it, and a click on the menu item changes the check mark even if the change fails.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) fn sync_open_slack_links<R: Runtime>(app: &AppHandle<R>) {
    let app = app.clone();
    link_handler::access(move || {
        let Some(item) = app.try_state::<OpenSlackLinksItem<R>>() else {
            return;
        };
        // Tauri changes the menu item on the main thread.
        if let Err(error) = item.0.set_checked(system_link_handler(&app).is_tlack()) {
            log::warn!("failed to update the menu item of the Slack links: {error}");
        }
    });
}

/// Registers the current path of Tlack for `slack://` links if the user selected Tlack before, and
/// shows the state in the menu.
#[cfg(target_os = "linux")]
pub(crate) fn refresh_open_slack_links<R: Runtime>(app: &AppHandle<R>) {
    let handler_app = app.clone();
    link_handler::access(move || {
        link_handler::refresh(
            &system_link_handler(&handler_app),
            Box::new(|result| {
                if let Err(error) = result {
                    log::warn!("failed to register Tlack for Slack links again: {error}");
                }
            }),
        );
    });
    sync_open_slack_links(app);
}

/// Makes Tlack open `slack://` links or returns them to the Slack app, and reports a failure to
/// the user.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn toggle_slack_links<R: Runtime>(app: &AppHandle<R>) {
    let app = app.clone();
    link_handler::access(move || {
        let report_app = app.clone();
        link_handler::toggle(
            &system_link_handler(&app),
            Box::new(move |result| {
                if let Err(error) = result {
                    log::warn!("failed to change the application for Slack links: {error}");
                    dialog::show_message(
                        &report_app,
                        OPEN_SLACK_LINKS_TEXT,
                        &format!("The app that opens Slack links did not change: {error}"),
                        MessageDialogKind::Error,
                    );
                }
                sync_open_slack_links(&report_app);
            }),
        );
    });
}

/// Applies `change` to the zoom of the main window and stores the new zoom.
fn change_zoom<R: Runtime>(app: &AppHandle<R>, change: ZoomChange) {
    let store = app.state::<SettingsStore>();
    let result = store
        .update(|settings| settings.zoom = change.apply(settings.zoom()).factor())
        .and_then(|settings| {
            if let Some(window) = app.get_webview_window(window::MAIN_WINDOW_LABEL) {
                window.set_zoom(settings.zoom().factor())?;
            }
            Ok(())
        });
    if let Err(error) = result {
        log::warn!("failed to change the zoom: {error}");
    }
}

/// Handles a click on a menu item.
pub(crate) fn handle_menu_event<R: Runtime>(app: &AppHandle<R>, event: &MenuEvent) {
    let Some(action) = action_for(event.id().as_ref()) else {
        return;
    };
    let main = app.get_webview_window(window::MAIN_WINDOW_LABEL);
    let result = match action {
        MenuAction::CheckForUpdates => {
            updater::check_interactively(app);
            Ok(())
        }
        #[cfg(target_os = "macos")]
        MenuAction::ToggleStartAtLogin => {
            toggle_start_at_login(app);
            Ok(())
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        MenuAction::ToggleSlackLinks => {
            toggle_slack_links(app);
            Ok(())
        }
        MenuAction::Reload => main.map_or(Ok(()), |window| window.reload()),
        MenuAction::Zoom(change) => {
            change_zoom(app, change);
            Ok(())
        }
        MenuAction::Eval(script) => main.map_or(Ok(()), |window| window.eval(script)),
        MenuAction::OpenProjectPage => {
            if let Err(error) = app.opener().open_url(PROJECT_URL, None::<&str>) {
                log::warn!("failed to open the project page: {error}");
            }
            Ok(())
        }
        #[cfg(debug_assertions)]
        MenuAction::OpenDevtools => {
            if let Some(window) = window::show_main_window(app) {
                window.open_devtools();
            }
            Ok(())
        }
    };
    if let Err(error) = result {
        log::warn!("menu action {action:?} failed: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_items_map_to_actions() {
        let cases = [
            (id::CHECK_FOR_UPDATES, MenuAction::CheckForUpdates),
            #[cfg(target_os = "macos")]
            (id::START_AT_LOGIN, MenuAction::ToggleStartAtLogin),
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            (id::OPEN_SLACK_LINKS, MenuAction::ToggleSlackLinks),
            (id::RELOAD, MenuAction::Reload),
            (id::ACTUAL_SIZE, MenuAction::Zoom(ZoomChange::Reset)),
            (id::ZOOM_IN, MenuAction::Zoom(ZoomChange::In)),
            (id::ZOOM_OUT, MenuAction::Zoom(ZoomChange::Out)),
            (id::BACK, MenuAction::Eval(HISTORY_BACK_SCRIPT)),
            (id::FORWARD, MenuAction::Eval(HISTORY_FORWARD_SCRIPT)),
            (id::PROJECT_PAGE, MenuAction::OpenProjectPage),
        ];
        for (menu_id, expected) in cases {
            assert_eq!(action_for(menu_id), Some(expected), "{menu_id}");
        }
    }

    #[test]
    fn predefined_items_have_no_action() {
        assert_eq!(action_for("quit"), None);
    }

    #[test]
    fn zoom_changes_step_and_reset() {
        let zoomed = Zoom::new(1.5);
        assert_eq!(ZoomChange::Reset.apply(zoomed), Zoom::default());
        assert_eq!(ZoomChange::In.apply(zoomed), Zoom::new(1.6));
        assert_eq!(ZoomChange::Out.apply(zoomed), Zoom::new(1.4));
    }

    #[test]
    fn project_url_is_https() {
        assert!(PROJECT_URL.starts_with("https://"));
    }
}
