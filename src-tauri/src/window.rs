//! The main window that shows Slack, and in-app pop-up windows for sign-in flows.

use std::sync::atomic::{AtomicU32, Ordering};

use tauri::webview::{NewWindowFeatures, NewWindowResponse, PageLoadEvent};
use tauri::{AppHandle, Manager, Runtime, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

use crate::download;
use crate::error::Result;
use crate::inject::{self, InjectConfig};
#[cfg(any(target_os = "macos", target_os = "linux"))]
use crate::menu;
use crate::navigation::{self, NavigationDecision, NewWindowDecision};
use crate::notification::Notifier;
use crate::permissions;
use crate::settings::SettingsStore;
use crate::slack;
use crate::title;
#[cfg(target_os = "macos")]
use crate::toolbar;
use crate::user_agent::{TargetOs, user_agent_for};
use crate::zoom::Zoom;

/// Label of the main window. The `slack-remote` capability grants IPC to this window only.
pub(crate) const MAIN_WINDOW_LABEL: &str = "main";

/// Title of the main window until Slack sets the page title.
const WINDOW_TITLE: &str = crate::APP_NAME;

/// Initial size of the main window in logical pixels. The window-state plugin restores the size
/// of later launches.
const DEFAULT_SIZE: (f64, f64) = (1280.0, 800.0);

/// Smallest size of the main window in logical pixels.
const MIN_SIZE: (f64, f64) = (640.0, 480.0);

/// Prefix of pop-up window labels. Pop-up windows get no capability and therefore no IPC.
const POPUP_LABEL_PREFIX: &str = "popup-";

/// Page that a pop-up window starts with. The webview loads the requested URL into the pop-up
/// itself, so that `window.opener` keeps working.
const POPUP_INITIAL_URL: &str = "about:blank";

/// Horizontal space that the traffic lights occupy: the 12-pixel inset on both sides of the
/// 52-pixel button group, as AppKit places them in a title bar with a compact toolbar (see
/// `toolbar.rs`). Matches the width of Slack's native UI spacer.
const TRAFFIC_LIGHT_INSET: f64 = 76.0;

/// Counter for unique pop-up window labels.
static NEXT_POPUP: AtomicU32 = AtomicU32::new(1);

/// Returns the label of a new pop-up window.
fn popup_label(number: u32) -> String {
    format!("{POPUP_LABEL_PREFIX}{number}")
}

/// Opens `url` with the default application of the system.
fn open_externally<R: Runtime>(app: &AppHandle<R>, url: &Url) {
    if let Err(error) = app.opener().open_url(url.as_str(), None::<&str>) {
        log::warn!("failed to open a {} URL externally: {error}", url.scheme());
    }
}

/// Applies the navigation policy. Returns whether the webview may load `url`.
fn handle_navigation<R: Runtime>(app: &AppHandle<R>, url: &Url) -> bool {
    match navigation::decide_navigation(url) {
        NavigationDecision::Allow => true,
        NavigationDecision::OpenExternally => {
            open_externally(app, url);
            false
        }
        NavigationDecision::Deny => {
            log::warn!("blocked a navigation to a {} URL", url.scheme());
            false
        }
    }
}

/// Applies the new window policy to a `window.open` call or a `target="_blank"` link.
fn handle_new_window<R: Runtime>(
    app: &AppHandle<R>,
    url: &Url,
    features: NewWindowFeatures,
) -> NewWindowResponse<R> {
    match navigation::decide_new_window(url, features.size().is_some()) {
        NewWindowDecision::OpenInMainWindow => {
            open_in_main_window(app, url);
            NewWindowResponse::Deny
        }
        NewWindowDecision::OpenPopup => match create_popup(app, url, features) {
            Ok(window) => NewWindowResponse::Create { window },
            Err(error) => {
                log::warn!("failed to open a pop-up window: {error}");
                NewWindowResponse::Deny
            }
        },
        NewWindowDecision::OpenExternally => {
            open_externally(app, url);
            NewWindowResponse::Deny
        }
        NewWindowDecision::Deny => {
            log::warn!("blocked a new window for a {} URL", url.scheme());
            NewWindowResponse::Deny
        }
    }
}

/// Shows the main window and loads `url` in it.
pub(crate) fn open_in_main_window<R: Runtime>(app: &AppHandle<R>, url: &Url) {
    let Some(window) = show_main_window(app) else {
        log::warn!("failed to find the main window for a {} URL", url.scheme());
        return;
    };
    load(&window, url);
}

/// Shows the main window with `page`, the page of a link, or with its current page. Loads `page`
/// only if the window shows another one, because a load discards the state of the Slack page.
///
/// Opens the main window again if the user closed it. On Linux, a pop-up window keeps the
/// application running after the main window closed.
///
/// The work runs on the main thread, because the webview reports its URL there. On Linux, links
/// arrive on the thread of the D-Bus connection. The exit waits for the D-Bus thread, so the
/// thread must not wait for the main thread.
pub(crate) fn show_page<R: Runtime>(app: &AppHandle<R>, page: Option<Url>) {
    let handle = app.clone();
    let result = app.run_on_main_thread(move || {
        let Some(window) = show_main_window(&handle) else {
            reopen_main_window(&handle, page);
            return;
        };
        if let Some(page) = page
            && !slack::shows_page(window.url().ok().as_ref(), &page)
        {
            load(&window, &page);
        }
    });
    if let Err(error) = result {
        log::warn!("failed to schedule the page of a link: {error}");
    }
}

/// Creates the main window again with `page`, or with the start page of Slack.
///
/// Does nothing on Windows: the creation of a window in an event handler can stop the application
/// there, and the second launch arrives in an event handler.
fn reopen_main_window<R: Runtime>(app: &AppHandle<R>, page: Option<Url>) {
    if cfg!(target_os = "windows") {
        log::warn!("failed to find the main window for a second launch");
        return;
    }
    let zoom = app.state::<SettingsStore>().get().zoom();
    let result = page
        .map_or_else(|| slack::CLIENT_URL.parse().map_err(Into::into), Ok)
        .and_then(|page| create_main_window(app, zoom, page));
    if let Err(error) = result {
        log::warn!("failed to open the main window again: {error}");
    }
}

/// Loads `url` in the main window `window`.
fn load<R: Runtime>(window: &WebviewWindow<R>, url: &Url) {
    if let Err(error) = window.navigate(url.clone()) {
        log::warn!(
            "failed to load a {} URL in the main window: {error}",
            url.scheme()
        );
    }
}

/// Creates an in-app pop-up window, used by sign-in flows that rely on `window.opener`.
fn create_popup<R: Runtime>(
    app: &AppHandle<R>,
    url: &Url,
    features: NewWindowFeatures,
) -> Result<WebviewWindow<R>> {
    let label = popup_label(NEXT_POPUP.fetch_add(1, Ordering::Relaxed));
    let navigation_app = app.clone();
    let new_window_app = app.clone();
    let mut builder =
        WebviewWindowBuilder::new(app, label, WebviewUrl::External(POPUP_INITIAL_URL.parse()?))
            .title(url.host_str().unwrap_or_default())
            .window_features(features)
            .on_navigation(move |url| handle_navigation(&navigation_app, url))
            .on_new_window(move |url, features| handle_new_window(&new_window_app, &url, features))
            .on_document_title_changed(|window, title| {
                if let Err(error) = window.set_title(&title) {
                    log::warn!("failed to update a pop-up title: {error}");
                }
            });
    if let Some(user_agent) = user_agent_for(TargetOs::current()) {
        builder = builder.user_agent(user_agent);
    }
    Ok(builder.build()?)
}

/// Whether the main window shows the integrated title bar. Managed as application state.
#[cfg(target_os = "macos")]
#[derive(Debug)]
struct TitleBarState {
    overlay: std::sync::atomic::AtomicBool,
}

/// Shows the integrated title bar on the Slack client and the standard title bar elsewhere:
/// sign-in pages have no top bar to drag the window by or to keep the traffic lights clear of.
#[cfg(target_os = "macos")]
fn update_title_bar<R: Runtime>(window: &WebviewWindow<R>, url: &Url) {
    use tauri::TitleBarStyle;

    let overlay = slack::is_client_url(url);
    let state = window.state::<TitleBarState>();
    if state.overlay.swap(overlay, Ordering::Relaxed) == overlay {
        return;
    }
    let style = if overlay {
        TitleBarStyle::Overlay
    } else {
        TitleBarStyle::Visible
    };
    let handle = window.clone();
    let result = window.run_on_main_thread(move || {
        if let Err(error) = handle.set_title_bar_style(style) {
            log::warn!("failed to change the title bar style: {error}");
        }
        toolbar::set_integrated_toolbar(&handle, overlay);
    });
    if let Err(error) = result {
        log::warn!("failed to schedule a title bar change: {error}");
    }
}

/// Handles a page load of the main window.
fn handle_page_load<R: Runtime>(window: &WebviewWindow<R>, url: &Url, event: PageLoadEvent) {
    if event == PageLoadEvent::Started {
        window.state::<Notifier>().forget_page_notifications();
    }
    #[cfg(target_os = "macos")]
    update_title_bar(window, url);
    #[cfg(not(target_os = "macos"))]
    let _ = url;
}

/// Creates the main window and loads `page`, which is a page of the Slack client.
pub(crate) fn create_main_window<R: Runtime>(
    app: &AppHandle<R>,
    zoom: Zoom,
    page: Url,
) -> Result<WebviewWindow<R>> {
    let os = TargetOs::current();
    let script = inject::initialization_script(&InjectConfig::for_os(os, TRAFFIC_LIGHT_INSET))?;
    let navigation_app = app.clone();
    let new_window_app = app.clone();
    let mut builder = WebviewWindowBuilder::new(app, MAIN_WINDOW_LABEL, WebviewUrl::External(page))
        .title(WINDOW_TITLE)
        .inner_size(DEFAULT_SIZE.0, DEFAULT_SIZE.1)
        .min_inner_size(MIN_SIZE.0, MIN_SIZE.1)
        // The window-state plugin restores the size and position while the window is hidden.
        .visible(false)
        // Slack handles file drops itself; the native handler would swallow them.
        .disable_drag_drop_handler()
        .initialization_script(script)
        .on_navigation(move |url| handle_navigation(&navigation_app, url))
        .on_new_window(move |url, features| handle_new_window(&new_window_app, &url, features))
        .on_document_title_changed(|window, title| title::handle_title_changed(&window, &title))
        .on_page_load(|window, payload| handle_page_load(&window, payload.url(), payload.event()))
        .on_download(|webview, event| download::handle_download(&webview, event))
        .on_permission_request(|webview, kind| {
            permissions::decide_permission(webview.url().ok().as_ref(), kind)
        });
    if let Some(user_agent) = user_agent_for(os) {
        builder = builder.user_agent(user_agent);
    }
    #[cfg(target_os = "macos")]
    {
        app.manage(TitleBarState {
            overlay: std::sync::atomic::AtomicBool::new(true),
        });
        builder = builder
            .title_bar_style(tauri::TitleBarStyle::Overlay)
            .hidden_title(true);
    }
    let window = builder.build()?;
    window.set_zoom(zoom.factor())?;
    #[cfg(target_os = "macos")]
    {
        toolbar::set_integrated_toolbar(&window, true);
        hide_on_close(&window);
    }
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    sync_menu_on_focus(&window);
    window.show()?;
    Ok(window)
}

/// Hides the main window instead of closing it, as macOS applications do. The Dock icon and
/// the single-instance handler show it again.
#[cfg(target_os = "macos")]
fn hide_on_close<R: Runtime>(window: &WebviewWindow<R>) {
    let handle = window.clone();
    window.on_window_event(move |event| {
        if let tauri::WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            if let Err(error) = handle.hide() {
                log::warn!("failed to hide the main window: {error}");
            }
        }
    });
}

/// Updates the menu when the user returns to the window, for example from the settings of the
/// system.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn sync_menu_on_focus<R: Runtime>(window: &WebviewWindow<R>) {
    let app = window.app_handle().clone();
    window.on_window_event(move |event| {
        if matches!(event, tauri::WindowEvent::Focused(true)) {
            #[cfg(target_os = "macos")]
            menu::sync_start_at_login(&app);
            menu::sync_open_slack_links(&app);
        }
    });
}

/// Shows, restores, and focuses the main window. Returns the window if it exists.
pub(crate) fn show_main_window<R: Runtime>(app: &AppHandle<R>) -> Option<WebviewWindow<R>> {
    let window = app.get_webview_window(MAIN_WINDOW_LABEL)?;
    for result in [window.unminimize(), window.show(), window.set_focus()] {
        if let Err(error) = result {
            log::warn!("failed to show the main window: {error}");
        }
    }
    Some(window)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn popup_labels_are_unique_and_not_the_main_label() {
        assert_eq!(popup_label(1), "popup-1");
        assert_ne!(popup_label(1), popup_label(2));
        assert_ne!(popup_label(1), MAIN_WINDOW_LABEL);
    }

    #[test]
    fn popup_initial_url_is_valid() {
        assert!(POPUP_INITIAL_URL.parse::<Url>().is_ok());
    }
}
