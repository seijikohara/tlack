//! Message dialogs.
//!
//! The dialogs are sheets on the main window. Without a parent window, the dialog plugin falls
//! back to a system alert on macOS, which another process shows and which can stop responding.

use tauri::{AppHandle, Runtime};
use tauri_plugin_dialog::{DialogExt, MessageDialogBuilder, MessageDialogKind};

use crate::window;

/// Shows `message` with a single button.
pub(crate) fn show_message<R: Runtime>(
    app: &AppHandle<R>,
    title: &str,
    message: &str,
    kind: MessageDialogKind,
) {
    message_dialog(app, title, message).kind(kind).show(|_| {});
}

/// Returns a dialog that shows `message` as a sheet on the main window. Shows the main window
/// first, because the user may have closed (hidden) it.
pub(crate) fn message_dialog<R: Runtime>(
    app: &AppHandle<R>,
    title: &str,
    message: impl Into<String>,
) -> MessageDialogBuilder<R> {
    let dialog = app.dialog().message(message).title(title);
    match window::show_main_window(app) {
        Some(main_window) => dialog.parent(&main_window),
        None => dialog,
    }
}
