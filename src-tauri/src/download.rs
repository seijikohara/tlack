//! File downloads from the Slack webview.
//!
//! The webview picks the destination: the user's download directory, with a numbered name when
//! the file exists. On macOS the webview cancels every download unless a handler accepts it, and
//! it does not report the destination when the download finishes, so the handler remembers the
//! destination of each request.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use tauri::webview::DownloadEvent;
use tauri::{Manager, Runtime, Url, Webview};

use crate::notification::{ClickTarget, Notifier};

/// Title of the notification for a finished download.
const FINISHED_TITLE: &str = "Download finished";

/// Title of the notification for a failed download.
const FAILED_TITLE: &str = "Download failed";

/// Destinations of downloads in progress, keyed by URL. Managed as application state.
#[derive(Debug, Default)]
pub(crate) struct Downloads {
    destinations: Mutex<HashMap<Url, PathBuf>>,
}

impl Downloads {
    fn start(&self, url: Url, destination: PathBuf) {
        self.destinations
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(url, destination);
    }

    fn finish(&self, url: &Url) -> Option<PathBuf> {
        self.destinations
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(url)
    }
}

/// Returns whether the webview may write a download to `destination`.
fn is_acceptable_destination(destination: &Path) -> bool {
    destination.is_absolute() && destination.file_name().is_some()
}

/// Returns the title and body of the notification for a finished download.
fn finished_message(path: Option<&Path>, url: &Url, success: bool) -> (String, String) {
    let title = if success {
        FINISHED_TITLE
    } else {
        FAILED_TITLE
    };
    let name = path
        .and_then(Path::file_name)
        .map(|name| name.to_string_lossy().into_owned())
        .or_else(|| {
            url.path_segments()
                .and_then(|mut segments| segments.next_back())
                .filter(|segment| !segment.is_empty())
                .map(str::to_owned)
        })
        .unwrap_or_default();
    (title.to_owned(), name)
}

/// Handles a download event of the main window. Returns whether to continue the download.
pub(crate) fn handle_download<R: Runtime>(webview: &Webview<R>, event: DownloadEvent<'_>) -> bool {
    match event {
        DownloadEvent::Requested { url, destination } => {
            if !is_acceptable_destination(destination) {
                log::warn!("refusing a download to {}", destination.display());
                return false;
            }
            log::info!("downloading to {}", destination.display());
            webview.state::<Downloads>().start(url, destination.clone());
            true
        }
        DownloadEvent::Finished { url, path, success } => {
            let path = webview.state::<Downloads>().finish(&url).or(path);
            let (title, body) = finished_message(path.as_deref(), &url, success);
            let target = match path {
                Some(path) if success => ClickTarget::File(path),
                _ => ClickTarget::MainWindow,
            };
            if let Err(error) = webview.state::<Notifier>().notify(title, body, target) {
                log::warn!("failed to notify about a download: {error}");
            }
            true
        }
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(value: &str) -> Url {
        value.parse().unwrap()
    }

    #[test]
    fn destinations_must_be_absolute_file_paths() {
        // The temporary directory is absolute on every platform; "/Users/..." is not on Windows.
        let absolute_file = std::env::temp_dir().join("report.pdf");

        assert!(is_acceptable_destination(&absolute_file));
        assert!(!is_acceptable_destination(Path::new("report.pdf")));
        assert!(!is_acceptable_destination(Path::new("/")));
    }

    #[test]
    fn downloads_remember_destinations_until_finished() {
        let downloads = Downloads::default();
        let source = url("https://files.slack.com/files-pri/T1-F1/report.pdf");
        downloads.start(source.clone(), "/d/report.pdf".into());

        assert_eq!(downloads.finish(&source), Some("/d/report.pdf".into()));
        assert_eq!(downloads.finish(&source), None);
    }

    #[test]
    fn finished_message_prefers_the_destination_name() {
        let source = url("https://files.slack.com/files-pri/T1-F1/original.pdf");

        assert_eq!(
            finished_message(Some(Path::new("/d/report (1).pdf")), &source, true),
            (FINISHED_TITLE.to_owned(), "report (1).pdf".to_owned())
        );
        assert_eq!(
            finished_message(None, &source, false),
            (FAILED_TITLE.to_owned(), "original.pdf".to_owned())
        );
        assert_eq!(
            finished_message(None, &url("blob:https://app.slack.com/1234"), true),
            (FINISHED_TITLE.to_owned(), String::new())
        );
    }
}
