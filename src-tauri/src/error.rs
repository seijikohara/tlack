//! Error type of the application.

use serde::{Serialize, Serializer};

/// Errors that application code and commands return.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    /// The page sent a notification that fails validation.
    #[error("invalid notification: {0}")]
    InvalidNotification(&'static str),
    #[error(transparent)]
    Tauri(#[from] tauri::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Url(#[from] url::ParseError),
    #[error(transparent)]
    Notification(#[from] tauri_plugin_notification::Error),
    #[error(transparent)]
    Opener(#[from] tauri_plugin_opener::Error),
    #[error(transparent)]
    Updater(#[from] tauri_plugin_updater::Error),
    #[cfg(target_os = "macos")]
    #[error(transparent)]
    LoginItem(#[from] smappservice_rs::ServiceManagementError),
    /// Tlack returns the `slack://` links only to the official Slack app.
    #[cfg(target_os = "macos")]
    #[error("the Slack app is not installed. Install it, and select the command again.")]
    SlackAppMissing,
    #[cfg(target_os = "macos")]
    #[error("macOS rejected the change.")]
    LinkHandlerRejected,
    #[cfg(target_os = "linux")]
    #[error(transparent)]
    LinkHandler(#[from] tauri_plugin_deep_link::Error),
}

/// Commands return errors to the page as their message. The message never contains page data.
impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

/// Result type of the application.
pub(crate) type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_serialize_as_their_message() {
        let error = Error::InvalidNotification("the title is empty");
        assert_eq!(
            serde_json::to_value(&error).unwrap(),
            serde_json::json!("invalid notification: the title is empty")
        );
    }
}
