//! Automatic updates from GitHub Releases.
//!
//! The updater plugin downloads `latest.json` from the endpoint in `tauri.conf.json` and verifies
//! every update with the public key there. Rust drives the update so that the Slack page needs no
//! updater permission.

use tauri::{AppHandle, Runtime};
use tauri_plugin_dialog::{MessageDialogButtons, MessageDialogKind};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::APP_NAME;
use crate::dialog::{message_dialog, show_message};
use crate::error::Result;
use crate::version::display_version;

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
    let current_version = display_version(current_version);
    let new_version = display_version(new_version);
    format!(
        "{APP_NAME} {new_version} is available. You have {current_version}.\n\nInstall the update and restart {APP_NAME}?"
    )
}

/// Returns the message that reports that no update is available.
fn up_to_date_message(current_version: &str) -> String {
    let current_version = display_version(current_version);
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
                    DIALOG_TITLE,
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
            show_message(
                app,
                DIALOG_TITLE,
                &up_to_date_message(&version),
                MessageDialogKind::Info,
            );
        }
    }
    Ok(())
}

/// Asks the user to install `update`, then installs it and restarts.
fn offer<R: Runtime>(app: &AppHandle<R>, update: Update) {
    let handle = app.clone();
    message_dialog(
        app,
        DIALOG_TITLE,
        offer_message(&update.current_version, &update.version),
    )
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
                DIALOG_TITLE,
                &format!("The update could not be installed: {error}"),
                MessageDialogKind::Error,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offer_message_names_both_versions() {
        let message = offer_message("2026.12.31-2", "2027.1.5-1");
        assert!(message.contains("Tlack 2027.01.05-1 is available"));
        assert!(message.contains("You have 2026.12.31-2"));
    }

    #[test]
    fn up_to_date_message_names_the_version() {
        assert_eq!(
            up_to_date_message("2027.1.5-1"),
            "Tlack 2027.01.05-1 is the latest version."
        );
    }
}
