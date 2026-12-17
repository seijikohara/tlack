//! Policy for webview permission requests (microphone, camera, screen capture).

use tauri::Url;
use tauri::webview::{PermissionKind, PermissionResponse};

use crate::slack;

/// Permissions that Slack uses for audio clips, video clips, and screen sharing.
const MEDIA_PERMISSIONS: &[PermissionKind] = &[
    PermissionKind::Microphone,
    PermissionKind::Camera,
    PermissionKind::DisplayCapture,
];

/// Decides a permission request from the page at `page_url`.
///
/// Slack pages get media access without a webview prompt; the operating system still asks the
/// user once per application. Other pages and other permissions keep the platform default.
pub(crate) fn decide_permission(
    page_url: Option<&Url>,
    kind: PermissionKind,
) -> PermissionResponse {
    let is_slack = page_url.is_some_and(slack::is_slack_url);
    if is_slack && MEDIA_PERMISSIONS.contains(&kind) {
        PermissionResponse::Allow
    } else {
        PermissionResponse::Default
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(value: &str) -> Url {
        value.parse().unwrap()
    }

    #[test]
    fn slack_pages_get_media_permissions() {
        let page = url("https://app.slack.com/client/T1/C1");
        for kind in MEDIA_PERMISSIONS {
            assert_eq!(
                decide_permission(Some(&page), *kind),
                PermissionResponse::Allow
            );
        }
    }

    #[test]
    fn other_permissions_keep_the_platform_default() {
        let page = url("https://app.slack.com/client");
        for kind in [
            PermissionKind::Geolocation,
            PermissionKind::ClipboardRead,
            PermissionKind::Notifications,
        ] {
            assert_eq!(
                decide_permission(Some(&page), kind),
                PermissionResponse::Default
            );
        }
    }

    #[test]
    fn other_pages_keep_the_platform_default() {
        let page = url("https://accounts.google.com/");
        assert_eq!(
            decide_permission(Some(&page), PermissionKind::Microphone),
            PermissionResponse::Default
        );
        assert_eq!(
            decide_permission(None, PermissionKind::Camera),
            PermissionResponse::Default
        );
    }
}
