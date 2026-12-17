//! Native notifications for Slack messages and finished downloads.
//!
//! The injected script replaces `window.Notification` and calls the [`notify`] command. Rust
//! validates the request, shows a native notification, and remembers what a click on it leads
//! to. Native identifiers are independent of the identifiers that the page assigns, so a click
//! on a notification from an earlier page load never reaches a different notification.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use serde::Deserialize;
use tauri::{AppHandle, Manager, Runtime, State};
use tauri_plugin_notification::{ActiveNotification, NotificationExt};
use tauri_plugin_opener::OpenerExt;

use crate::error::{Error, Result};
use crate::window;

/// Name of the global function that dispatches a click to the page. Keep it in sync with
/// `NOTIFICATION_CLICK_FUNCTION` in `src/notification.ts`.
const NOTIFICATION_CLICK_FUNCTION: &str = "__tlackNotificationClick";

/// Action identifier that the notification plugin reports for a click on the notification.
const TAP_ACTION: &str = "tap";

/// Number of notifications whose click target is remembered. Matches
/// `MAX_TRACKED_NOTIFICATIONS` in `src/notification.ts`.
const MAX_TRACKED_NOTIFICATIONS: usize = 100;

/// Longest title in characters. Longer titles are truncated.
const MAX_TITLE_CHARS: usize = 256;

/// Longest body in characters. Longer bodies are truncated.
const MAX_BODY_CHARS: usize = 2048;

/// Appended to truncated text.
const ELLIPSIS: char = '…';

/// A notification request from the page. Mirrors `NotifyRequest` in `src/ipc.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NotificationRequest {
    /// Identifier that the page assigned to the notification.
    pub(crate) id: u32,
    pub(crate) title: String,
    pub(crate) body: String,
}

/// A validated notification, ready to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NativeNotification {
    /// Identifier of the native notification.
    pub(crate) id: i32,
    pub(crate) title: String,
    pub(crate) body: String,
}

/// What a click on a native notification leads to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ClickTarget {
    /// The page notification with this identifier.
    Page(u32),
    /// A downloaded file to reveal in the file manager.
    File(PathBuf),
    /// The main window.
    MainWindow,
}

/// Shows native notifications. Tests replace the notification plugin with a recording sink.
pub(crate) trait NotificationSink: Send + Sync {
    /// Shows `notification`.
    fn show(&self, notification: &NativeNotification) -> Result<()>;
}

/// Removes control characters (except line breaks in the body) and truncates `text` to
/// `max_chars` characters.
fn sanitize(text: &str, max_chars: usize, keep_line_breaks: bool) -> String {
    let cleaned: String = text
        .chars()
        .map(|character| match character {
            '\n' if keep_line_breaks => '\n',
            '\t' | '\n' | '\r' => ' ',
            other => other,
        })
        .filter(|character| *character == '\n' || !character.is_control())
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.chars().count() <= max_chars {
        trimmed.to_owned()
    } else {
        let mut truncated: String = trimmed.chars().take(max_chars - 1).collect();
        truncated.push(ELLIPSIS);
        truncated
    }
}

/// Validates and sanitizes a request from the page. Returns the sanitized title and body.
pub(crate) fn validate(request: &NotificationRequest) -> Result<(String, String)> {
    if request.id == 0 {
        return Err(Error::InvalidNotification("the identifier is zero"));
    }
    let title = sanitize(&request.title, MAX_TITLE_CHARS, false);
    let body = sanitize(&request.body, MAX_BODY_CHARS, true);
    if title.is_empty() && body.is_empty() {
        return Err(Error::InvalidNotification("the title and body are empty"));
    }
    Ok((title, body))
}

/// Returns the script that dispatches a click to the page notification `page_id`.
pub(crate) fn click_script(page_id: u32) -> String {
    format!("window.{NOTIFICATION_CLICK_FUNCTION}?.({page_id});")
}

/// Click targets of recent notifications, keyed by native identifier.
#[derive(Debug)]
struct Registry {
    next_id: i32,
    targets: VecDeque<(i32, ClickTarget)>,
}

impl Default for Registry {
    fn default() -> Self {
        Self {
            next_id: 1,
            targets: VecDeque::new(),
        }
    }
}

impl Registry {
    fn register(&mut self, target: ClickTarget) -> i32 {
        let id = self.next_id;
        self.next_id = self.next_id.checked_add(1).unwrap_or(1);
        self.targets.push_back((id, target));
        if self.targets.len() > MAX_TRACKED_NOTIFICATIONS {
            self.targets.pop_front();
        }
        id
    }

    fn take(&mut self, id: i32) -> Option<ClickTarget> {
        let index = self.targets.iter().position(|(key, _)| *key == id)?;
        self.targets.remove(index).map(|(_, target)| target)
    }

    fn forget_pages(&mut self) {
        self.targets
            .retain(|(_, target)| !matches!(target, ClickTarget::Page(_)));
    }
}

/// Shows notifications and remembers their click targets. Managed as application state.
pub(crate) struct Notifier {
    sink: Arc<dyn NotificationSink>,
    registry: Mutex<Registry>,
}

impl std::fmt::Debug for Notifier {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Notifier")
            .field("registry", &self.registry)
            .finish_non_exhaustive()
    }
}

impl Notifier {
    /// Creates a notifier that shows notifications through `sink`.
    pub(crate) fn new(sink: Arc<dyn NotificationSink>) -> Self {
        Self {
            sink,
            registry: Mutex::new(Registry::default()),
        }
    }

    /// Shows a notification that leads to `target` when clicked.
    pub(crate) fn notify(&self, title: String, body: String, target: ClickTarget) -> Result<()> {
        let id = self
            .registry
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .register(target);
        self.sink.show(&NativeNotification { id, title, body })
    }

    /// Validates and shows a notification from the page.
    pub(crate) fn notify_page(&self, request: &NotificationRequest) -> Result<()> {
        let (title, body) = validate(request)?;
        self.notify(title, body, ClickTarget::Page(request.id))
    }

    /// Returns and forgets the click target of the native notification `id`.
    pub(crate) fn take_click_target(&self, id: i32) -> Option<ClickTarget> {
        self.registry
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take(id)
    }

    /// Forgets the click targets of page notifications. Called when a new page starts loading,
    /// because the new page does not know the notifications of the previous one.
    pub(crate) fn forget_page_notifications(&self) {
        self.registry
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .forget_pages();
    }
}

/// Shows notifications with the notification plugin.
#[derive(Debug)]
pub(crate) struct PluginSink<R: Runtime> {
    app: AppHandle<R>,
}

impl<R: Runtime> PluginSink<R> {
    pub(crate) const fn new(app: AppHandle<R>) -> Self {
        Self { app }
    }
}

impl<R: Runtime> NotificationSink for PluginSink<R> {
    fn show(&self, notification: &NativeNotification) -> Result<()> {
        let mut builder = self
            .app
            .notification()
            .builder()
            .id(notification.id)
            .title(&notification.title);
        if !notification.body.is_empty() {
            builder = builder.body(&notification.body);
        }
        builder.show()?;
        Ok(())
    }
}

/// Shows a notification for the Slack page. Granted to `https://app.slack.com` through the
/// `allow-notify` permission of the `slack-remote` capability.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri commands receive their arguments by value"
)]
pub(crate) fn notify(request: NotificationRequest, notifier: State<'_, Notifier>) -> Result<()> {
    notifier.notify_page(&request)
}

/// Routes clicks on native notifications. Register it before the first notification is shown:
/// the plugin reports clicks only for notifications shown after a handler exists.
pub(crate) fn listen_for_clicks<R: Runtime>(app: &AppHandle<R>) -> Result<()> {
    let handle = app.clone();
    app.notification().on_action(move |action| {
        if action.action_id() == TAP_ACTION {
            let id = action.notification().map(ActiveNotification::id);
            handle_click(&handle, id);
        }
    })?;
    Ok(())
}

fn handle_click<R: Runtime>(app: &AppHandle<R>, id: Option<i32>) {
    let target = id.and_then(|id| app.state::<Notifier>().take_click_target(id));
    match target {
        Some(ClickTarget::File(path)) => {
            if let Err(error) = app.opener().reveal_item_in_dir(&path) {
                log::warn!("failed to reveal {}: {error}", path.display());
            }
        }
        Some(ClickTarget::Page(page_id)) => {
            if let Some(main) = window::show_main_window(app)
                && let Err(error) = main.eval(click_script(page_id))
            {
                log::warn!("failed to dispatch a notification click: {error}");
            }
        }
        Some(ClickTarget::MainWindow) | None => {
            window::show_main_window(app);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Records the notifications that it shows.
    #[derive(Debug, Default)]
    pub(crate) struct RecordingSink {
        pub(crate) shown: Mutex<Vec<NativeNotification>>,
    }

    impl NotificationSink for RecordingSink {
        fn show(&self, notification: &NativeNotification) -> Result<()> {
            self.shown.lock().unwrap().push(notification.clone());
            Ok(())
        }
    }

    fn request(id: u32, title: &str, body: &str) -> NotificationRequest {
        NotificationRequest {
            id,
            title: title.to_owned(),
            body: body.to_owned(),
        }
    }

    fn notifier() -> (Arc<RecordingSink>, Notifier) {
        let sink = Arc::new(RecordingSink::default());
        let notifier = Notifier::new(sink.clone());
        (sink, notifier)
    }

    #[test]
    fn validate_rejects_a_zero_identifier() {
        assert!(matches!(
            validate(&request(0, "Alice", "Hello")),
            Err(Error::InvalidNotification(_))
        ));
    }

    #[test]
    fn validate_rejects_empty_notifications() {
        assert!(matches!(
            validate(&request(1, " \u{7} ", "\u{0}")),
            Err(Error::InvalidNotification(_))
        ));
    }

    #[test]
    fn validate_removes_control_characters() {
        let (title, body) =
            validate(&request(1, "Al\u{1b}ice\nB", "line 1\nline\t2\u{7}")).unwrap();
        assert_eq!(title, "Alice B");
        assert_eq!(body, "line 1\nline 2");
    }

    #[test]
    fn validate_truncates_long_text() {
        let (title, body) = validate(&request(
            1,
            &"t".repeat(MAX_TITLE_CHARS + 10),
            &"b".repeat(5000),
        ))
        .unwrap();
        assert_eq!(title.chars().count(), MAX_TITLE_CHARS);
        assert!(title.ends_with(ELLIPSIS));
        assert_eq!(body.chars().count(), MAX_BODY_CHARS);
    }

    #[test]
    fn click_script_calls_the_page_function() {
        assert_eq!(click_script(42), "window.__tlackNotificationClick?.(42);");
    }

    #[test]
    fn notify_page_shows_a_native_notification_and_remembers_the_target() {
        let (sink, notifier) = notifier();

        notifier.notify_page(&request(7, "Alice", "Hello")).unwrap();

        let shown = sink.shown.lock().unwrap().clone();
        assert_eq!(
            shown,
            vec![NativeNotification {
                id: 1,
                title: "Alice".to_owned(),
                body: "Hello".to_owned()
            }]
        );
        assert_eq!(notifier.take_click_target(1), Some(ClickTarget::Page(7)));
        assert_eq!(notifier.take_click_target(1), None);
    }

    #[test]
    fn invalid_requests_show_nothing() {
        let (sink, notifier) = notifier();

        assert!(notifier.notify_page(&request(1, "", "")).is_err());

        assert!(sink.shown.lock().unwrap().is_empty());
    }

    #[test]
    fn forgetting_page_notifications_keeps_file_notifications() {
        let (_, notifier) = notifier();
        notifier.notify_page(&request(3, "Alice", "Hello")).unwrap();
        notifier
            .notify(
                "Downloaded".to_owned(),
                "a.pdf".to_owned(),
                ClickTarget::File("/tmp/a.pdf".into()),
            )
            .unwrap();

        notifier.forget_page_notifications();

        assert_eq!(notifier.take_click_target(1), None);
        assert_eq!(
            notifier.take_click_target(2),
            Some(ClickTarget::File("/tmp/a.pdf".into()))
        );
    }

    #[test]
    fn registry_keeps_the_most_recent_targets() {
        let mut registry = Registry::default();
        for page_id in 1..=u32::try_from(MAX_TRACKED_NOTIFICATIONS + 1).unwrap() {
            registry.register(ClickTarget::Page(page_id));
        }

        assert_eq!(registry.take(1), None);
        assert_eq!(registry.take(2), Some(ClickTarget::Page(2)));
    }

    #[test]
    fn registry_wraps_identifiers_after_the_maximum() {
        let mut registry = Registry {
            next_id: i32::MAX,
            targets: VecDeque::new(),
        };

        assert_eq!(registry.register(ClickTarget::Page(1)), i32::MAX);
        assert_eq!(registry.register(ClickTarget::Page(2)), 1);
    }
}
