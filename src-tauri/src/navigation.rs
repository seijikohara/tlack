//! Policy for navigations and new window requests in the Slack webview.
//!
//! The functions here are pure so that the policy is testable without a webview. `window.rs`
//! applies the decisions.

use tauri::Url;

use crate::slack;

/// What to do with a navigation of the main window or one of its frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NavigationDecision {
    /// Load the URL in the webview.
    Allow,
    /// Open the URL with the default application and cancel the navigation.
    OpenExternally,
    /// Cancel the navigation.
    Deny,
}

/// What to do with a `window.open` call or a link with `target="_blank"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NewWindowDecision {
    /// Load the URL in the main window instead of a new window.
    OpenInMainWindow,
    /// Open the URL in an in-app pop-up window that keeps `window.opener`.
    OpenPopup,
    /// Open the URL with the default application.
    OpenExternally,
    /// Ignore the request.
    Deny,
}

/// URL schemes that load inside the webview. Sub-frame navigations also reach the navigation
/// handler, so `https` is not restricted by host: Slack embeds third-party content and
/// redirects to identity providers during sign-in.
const IN_APP_SCHEMES: &[&str] = &["https", "about", "blob", "data"];

/// URL schemes that the default application of the system handles.
const EXTERNAL_SCHEMES: &[&str] = &["mailto", "tel"];

/// URL schemes that open in the default browser.
const WEB_SCHEMES: &[&str] = &["http", "https"];

const ABOUT_BLANK: &str = "about:blank";

/// Decides how to handle a navigation to `url`.
pub(crate) fn decide_navigation(url: &Url) -> NavigationDecision {
    let scheme = url.scheme();
    if IN_APP_SCHEMES.contains(&scheme) {
        NavigationDecision::Allow
    } else if EXTERNAL_SCHEMES.contains(&scheme) {
        NavigationDecision::OpenExternally
    } else {
        NavigationDecision::Deny
    }
}

/// Decides how to handle a request to open `url` in a new window.
///
/// The Slack client and Slack's sign-in pages load in the main window: Slack opens its sign-in
/// pages in a new window to add a workspace, and the session must reach the web client of the
/// main window, which shares no cookies with the default browser.
///
/// `has_size` is `true` when the page passed a window size to `window.open`. Slack and its
/// integrations open sign-in pop-ups that way and expect `window.opener` to keep working, so
/// these requests get an in-app pop-up window. Plain links open in the default browser.
pub(crate) fn decide_new_window(url: &Url, has_size: bool) -> NewWindowDecision {
    let scheme = url.scheme();
    let is_web = WEB_SCHEMES.contains(&scheme);
    if slack::is_client_url(url) || slack::is_sign_in_url(url) {
        NewWindowDecision::OpenInMainWindow
    } else if has_size && (is_web || url.as_str() == ABOUT_BLANK) {
        NewWindowDecision::OpenPopup
    } else if is_web || EXTERNAL_SCHEMES.contains(&scheme) {
        NewWindowDecision::OpenExternally
    } else {
        NewWindowDecision::Deny
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(value: &str) -> Url {
        value.parse().unwrap()
    }

    #[test]
    fn decide_navigation_follows_the_scheme_policy() {
        let cases = [
            ("https://app.slack.com/client", NavigationDecision::Allow),
            (
                "https://accounts.google.com/o/oauth2",
                NavigationDecision::Allow,
            ),
            ("about:blank", NavigationDecision::Allow),
            ("blob:https://app.slack.com/1234", NavigationDecision::Allow),
            ("data:text/plain,hello", NavigationDecision::Allow),
            (
                "mailto:alice@example.com",
                NavigationDecision::OpenExternally,
            ),
            ("tel:+15550100", NavigationDecision::OpenExternally),
            ("http://example.com/", NavigationDecision::Deny),
            ("slack://open?team=T1", NavigationDecision::Deny),
            ("file:///etc/passwd", NavigationDecision::Deny),
            ("javascript:alert(1)", NavigationDecision::Deny),
        ];
        for (value, expected) in cases {
            assert_eq!(decide_navigation(&url(value)), expected, "{value}");
        }
    }

    #[test]
    fn decide_new_window_opens_sized_web_requests_as_popups() {
        let cases = [
            (
                "https://accounts.google.com/o/oauth2",
                NewWindowDecision::OpenPopup,
            ),
            ("http://example.com/", NewWindowDecision::OpenPopup),
            ("about:blank", NewWindowDecision::OpenPopup),
            (
                "mailto:alice@example.com",
                NewWindowDecision::OpenExternally,
            ),
            ("slack://open", NewWindowDecision::Deny),
        ];
        for (value, expected) in cases {
            assert_eq!(decide_new_window(&url(value), true), expected, "{value}");
        }
    }

    #[test]
    fn decide_new_window_opens_unsized_requests_externally() {
        let cases = [
            (
                "https://example.com/article",
                NewWindowDecision::OpenExternally,
            ),
            ("http://example.com/", NewWindowDecision::OpenExternally),
            (
                "mailto:alice@example.com",
                NewWindowDecision::OpenExternally,
            ),
            ("about:blank", NewWindowDecision::Deny),
            ("file:///etc/passwd", NewWindowDecision::Deny),
            ("javascript:alert(1)", NewWindowDecision::Deny),
        ];
        for (value, expected) in cases {
            assert_eq!(decide_new_window(&url(value), false), expected, "{value}");
        }
    }

    #[test]
    fn decide_new_window_opens_slack_sign_in_and_client_pages_in_the_main_window() {
        let values = [
            "https://slack.com/ssb/get-started?ssb_vid=1#/find",
            "https://acme.slack.com/signin",
            "https://app.slack.com/client/T1",
        ];
        for value in values {
            for has_size in [false, true] {
                let decision = decide_new_window(&url(value), has_size);

                assert_eq!(
                    decision,
                    NewWindowDecision::OpenInMainWindow,
                    "{value}, has_size: {has_size}"
                );
            }
        }
    }

    #[test]
    fn decide_new_window_opens_other_slack_pages_externally() {
        let decision = decide_new_window(&url("https://slack.com/help/articles/1"), false);

        assert_eq!(decision, NewWindowDecision::OpenExternally);
    }
}
