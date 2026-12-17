//! Automatic updates from GitHub Releases.
//!
//! The updater plugin downloads `latest.json` from the endpoint in `tauri.conf.json` and verifies
//! every update with the public key there. Rust drives the update so that the Slack page needs no
//! updater permission.
//!
//! The dialogs are sheets on the main window. Without a parent window, the dialog plugin falls
//! back to a system alert on macOS, which another process shows and which can stop responding.

use tauri::{AppHandle, Runtime};
use tauri_plugin_dialog::{
    DialogExt, MessageDialogBuilder, MessageDialogButtons, MessageDialogKind,
};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::APP_NAME;
use crate::error::Result;
use crate::window;

/// Title of the update dialogs.
const DIALOG_TITLE: &str = "Software Update";

/// Label of the button that installs an update.
const INSTALL_BUTTON: &str = "Install and Restart";

/// Label of the button that postpones an update.
const LATER_BUTTON: &str = "Later";

/// How the update check started.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trigger {
    /// At startup. Only an available update is shown; failures are logged.
    Startup,
    /// From the menu. Every outcome is shown.
    Menu,
}

/// Returns the message that offers `update`.
fn offer_message(current_version: &str, new_version: &str) -> String {
    format!(
        "{APP_NAME} {new_version} is available. You have {current_version}.\n\nInstall the update and restart {APP_NAME}?"
    )
}

/// Returns the message that reports that no update is available.
fn up_to_date_message(current_version: &str) -> String {
    format!("{APP_NAME} {current_version} is the latest version.")
}

/// Checks for an update at startup. Release builds only: debug builds are not published.
pub(crate) fn check_on_startup<R: Runtime>(app: &AppHandle<R>) {
    if cfg!(not(debug_assertions)) {
        spawn_check(app, Trigger::Startup);
    }
}

/// Checks for an update and reports every outcome in a dialog.
pub(crate) fn check_interactively<R: Runtime>(app: &AppHandle<R>) {
    spawn_check(app, Trigger::Menu);
}

fn spawn_check<R: Runtime>(app: &AppHandle<R>, trigger: Trigger) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(error) = check(&app, trigger).await {
            log::warn!("update check failed: {error}");
            if trigger == Trigger::Menu {
                show_message(
                    &app,
                    &format!("The update check failed: {error}"),
                    MessageDialogKind::Error,
                );
            }
        }
    });
}

async fn check<R: Runtime>(app: &AppHandle<R>, trigger: Trigger) -> Result<()> {
    if let Some(update) = app.updater()?.check().await? {
        offer(app, update);
    } else {
        log::info!("no update is available");
        if trigger == Trigger::Menu {
            let version = app.package_info().version.to_string();
            show_message(app, &up_to_date_message(&version), MessageDialogKind::Info);
        }
    }
    Ok(())
}

/// Asks the user to install `update`, then installs it and restarts.
fn offer<R: Runtime>(app: &AppHandle<R>, update: Update) {
    let handle = app.clone();
    message_dialog(app, offer_message(&update.current_version, &update.version))
        .kind(MessageDialogKind::Info)
        .buttons(MessageDialogButtons::OkCancelCustom(
            INSTALL_BUTTON.to_owned(),
            LATER_BUTTON.to_owned(),
        ))
        .show(move |confirmed| {
            if confirmed {
                tauri::async_runtime::spawn(install(handle, update));
            }
        });
}

async fn install<R: Runtime>(app: AppHandle<R>, update: Update) {
    log::info!("installing {APP_NAME} {}", update.version);
    match update.download_and_install(|_, _| {}, || {}).await {
        Ok(()) => app.restart(),
        Err(error) => {
            log::warn!("failed to install the update: {error}");
            show_message(
                &app,
                &format!("The update could not be installed: {error}"),
                MessageDialogKind::Error,
            );
        }
    }
}

fn show_message<R: Runtime>(app: &AppHandle<R>, message: &str, kind: MessageDialogKind) {
    message_dialog(app, message).kind(kind).show(|_| {});
}

/// Returns an update dialog that shows `message` as a sheet on the main window. Shows the main
/// window first, because the user may have closed (hidden) it before the check finished.
fn message_dialog<R: Runtime>(
    app: &AppHandle<R>,
    message: impl Into<String>,
) -> MessageDialogBuilder<R> {
    let dialog = app.dialog().message(message).title(DIALOG_TITLE);
    match window::show_main_window(app) {
        Some(main_window) => dialog.parent(&main_window),
        None => dialog,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offer_message_names_both_versions() {
        let message = offer_message("0.1.0", "0.2.0");
        assert!(message.contains("Tlack 0.2.0 is available"));
        assert!(message.contains("You have 0.1.0"));
    }

    #[test]
    fn up_to_date_message_names_the_version() {
        assert_eq!(
            up_to_date_message("0.1.0"),
            "Tlack 0.1.0 is the latest version."
        );
    }
}
