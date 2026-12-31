//! `slack://` links that other applications open.
//!
//! macOS sends the links as an event. Linux starts the application with the link as an argument. A
//! link is untrusted input: `slack.rs` decides which page it names, and the log never contains a
//! link, because a link that signs in contains a token.

use std::sync::{Mutex, PoisonError};

use tauri::{AppHandle, Manager, Runtime, Url};

use crate::slack;
use crate::window;

/// Page that a link names while the application starts.
#[derive(Debug)]
enum Startup {
    /// The main window does not exist yet.
    Waiting(Option<Url>),
    /// The main window exists and loads the pages of links itself.
    Finished,
}

/// Keeps the page of a link that arrives before the main window exists: macOS can deliver a link
/// before the setup of the application, and a second launch can deliver one during the setup.
#[derive(Debug)]
pub(crate) struct StartupPage(Mutex<Startup>);

impl Default for StartupPage {
    fn default() -> Self {
        Self(Mutex::new(Startup::Waiting(None)))
    }
}

impl StartupPage {
    /// Keeps `page` for the main window. Returns `page` if the main window already exists.
    fn keep(&self, page: Url) -> Option<Url> {
        match &mut *self.0.lock().unwrap_or_else(PoisonError::into_inner) {
            Startup::Waiting(waiting) => {
                *waiting = Some(page);
                None
            }
            Startup::Finished => Some(page),
        }
    }

    /// Returns whether the startup created the main window.
    fn is_finished(&self) -> bool {
        matches!(
            *self.0.lock().unwrap_or_else(PoisonError::into_inner),
            Startup::Finished
        )
    }

    /// Takes the page that the main window opens with.
    pub(crate) fn take(&self) -> Option<Url> {
        match &mut *self.0.lock().unwrap_or_else(PoisonError::into_inner) {
            Startup::Waiting(waiting) => waiting.take(),
            Startup::Finished => None,
        }
    }

    /// Records that the main window exists. Returns the page of a link that arrived after
    /// [`Self::take`].
    pub(crate) fn finish(&self) -> Option<Url> {
        let mut startup = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        match std::mem::replace(&mut *startup, Startup::Finished) {
            Startup::Waiting(waiting) => waiting,
            Startup::Finished => None,
        }
    }
}

/// Returns the `slack://` links in the command line `arguments`.
pub(crate) fn links_in(arguments: impl IntoIterator<Item = String>) -> Vec<Url> {
    arguments
        .into_iter()
        .filter_map(|argument| argument.parse::<Url>().ok())
        .filter(|url| url.scheme() == slack::LINK_SCHEME)
        .collect()
}

/// Shows the main window with the page of the first link in `links` that names one. Without such a
/// link, the main window keeps its page.
pub(crate) fn open<R: Runtime>(app: &AppHandle<R>, links: &[Url]) {
    let startup = app.state::<StartupPage>();
    let Some(page) = links.iter().find_map(slack::client_url_for_link) else {
        if !links.is_empty() {
            log::info!("showing the main window for a link that names no page");
        }
        // The startup shows the main window itself.
        if startup.is_finished() {
            window::show_page(app, None);
        }
        return;
    };
    if let Some(page) = startup.keep(page) {
        window::show_page(app, Some(page));
    }
}

#[cfg(test)]
mod tests {
    use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
    use tauri::{App, WebviewUrl, WebviewWindowBuilder};

    use super::*;

    const CHANNEL_LINK: &str = "slack://channel?team=T0123ABCD&id=C123ABC456";
    const CHANNEL_PAGE: &str = "https://app.slack.com/client/T0123ABCD/C123ABC456";
    const USER_LINK: &str = "slack://user?team=T0123ABCD&id=U123ABC456";
    const USER_PAGE: &str = "https://app.slack.com/client/T0123ABCD/U123ABC456";
    const WORKSPACE_LINK: &str = "slack://open?team=T0123ABCD";
    const SIGN_IN_LINK: &str = "slack://T0123ABCD/magic-login/1234-secret";

    fn url(value: &str) -> Url {
        value.parse().unwrap()
    }

    fn build_app() -> App<MockRuntime> {
        mock_builder()
            .manage(StartupPage::default())
            .build(mock_context(noop_assets()))
            .unwrap()
    }

    fn open_main_window(app: &App<MockRuntime>, page: &Url) {
        WebviewWindowBuilder::new(
            app,
            window::MAIN_WINDOW_LABEL,
            WebviewUrl::External(page.clone()),
        )
        .build()
        .unwrap();
    }

    fn main_window_page(app: &App<MockRuntime>) -> Url {
        app.get_webview_window(window::MAIN_WINDOW_LABEL)
            .unwrap()
            .url()
            .unwrap()
    }

    #[test]
    fn a_link_before_the_main_window_becomes_its_first_page() {
        let app = build_app();

        open(app.handle(), &[url(CHANNEL_LINK)]);

        let startup = app.state::<StartupPage>();
        assert_eq!(startup.take(), Some(url(CHANNEL_PAGE)));
        assert_eq!(startup.finish(), None);
    }

    #[test]
    fn a_link_during_the_creation_of_the_main_window_is_not_lost() {
        let app = build_app();
        let startup = app.state::<StartupPage>();
        assert_eq!(startup.take(), None);

        open(app.handle(), &[url(CHANNEL_LINK)]);

        assert_eq!(startup.finish(), Some(url(CHANNEL_PAGE)));
    }

    #[test]
    fn the_last_link_before_the_main_window_wins() {
        let app = build_app();

        open(app.handle(), &[url(CHANNEL_LINK)]);
        open(app.handle(), &[url(USER_LINK)]);

        assert_eq!(app.state::<StartupPage>().take(), Some(url(USER_PAGE)));
    }

    #[test]
    fn a_link_loads_its_page_in_the_running_main_window() {
        let app = build_app();
        open_main_window(&app, &url(slack::CLIENT_URL));
        app.state::<StartupPage>().finish();

        open(app.handle(), &[url(SIGN_IN_LINK), url(CHANNEL_LINK)]);

        assert_eq!(main_window_page(&app), url(CHANNEL_PAGE));
        assert_eq!(app.webview_windows().len(), 1);
    }

    #[test]
    fn a_link_to_the_current_page_does_not_load_it_again() {
        // A new load would remove the query.
        let current = url(&format!("{CHANNEL_PAGE}?cdn_fallback=1"));
        for link in [CHANNEL_LINK, WORKSPACE_LINK] {
            let app = build_app();
            open_main_window(&app, &current);
            app.state::<StartupPage>().finish();

            open(app.handle(), &[url(link)]);

            assert_eq!(main_window_page(&app), current, "{link}");
        }
    }

    #[test]
    fn a_link_without_a_page_keeps_the_page_of_the_main_window() {
        let app = build_app();
        open_main_window(&app, &url(slack::CLIENT_URL));
        app.state::<StartupPage>().finish();

        for links in [&[url(SIGN_IN_LINK)][..], &[url("slack://open")], &[]] {
            open(app.handle(), links);

            assert_eq!(main_window_page(&app), url(slack::CLIENT_URL));
        }
    }

    /// Windows receives no links, and Tlack does not open the main window again there.
    #[cfg(not(target_os = "windows"))]
    #[test]
    fn a_link_opens_the_main_window_again_after_the_user_closed_it() {
        use crate::settings::{SETTINGS_FILE_NAME, SettingsStore};

        let cases = [
            (CHANNEL_LINK, CHANNEL_PAGE),
            (SIGN_IN_LINK, slack::CLIENT_URL),
        ];
        for (link, page) in cases {
            let settings = tempfile::tempdir().unwrap();
            let app = build_app();
            app.manage(SettingsStore::load(
                settings.path().join(SETTINGS_FILE_NAME),
            ));
            app.state::<StartupPage>().finish();

            open(app.handle(), &[url(link)]);

            assert_eq!(main_window_page(&app), url(page), "{link}");
        }
    }

    #[test]
    fn a_link_without_a_page_during_the_startup_opens_no_window() {
        let app = build_app();

        open(app.handle(), &[url(SIGN_IN_LINK)]);

        assert!(app.webview_windows().is_empty());
    }

    #[test]
    fn only_arguments_with_a_slack_link_are_links() {
        let arguments = [
            "/usr/bin/tlack",
            "--flag",
            "https://example.com/",
            CHANNEL_LINK,
        ];

        let links = links_in(arguments.map(str::to_owned));

        assert_eq!(links, [url(CHANNEL_LINK)]);
    }
}
