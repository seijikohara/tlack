//! Slack URLs and hosts. Keep this module in sync with `src/slack-dom.ts`.

use tauri::Url;

/// Page that the main window opens at startup.
pub(crate) const CLIENT_URL: &str = "https://app.slack.com/client";

/// Host that serves the Slack web client. The `slack-remote` capability grants IPC to it.
const CLIENT_HOST: &str = "app.slack.com";

/// Path of the Slack web client on [`CLIENT_HOST`].
const CLIENT_PATH: &str = "/client";

/// Registrable domain of Slack. Sign-in pages live on it and on its subdomains.
const SLACK_DOMAIN: &str = "slack.com";

/// Paths of the Slack pages that sign in to a workspace. Slack opens them in a new window to add
/// a workspace; they load in the main window so that the session reaches the web client there.
const SIGN_IN_PATHS: &[&str] = &["/ssb", "/signin", "/workspace-signin", "/get-started"];

const HTTPS: &str = "https";

/// Returns whether `url` shows the Slack web client, the only page with the Slack top bar.
pub(crate) fn is_client_url(url: &Url) -> bool {
    url.scheme() == HTTPS
        && url.host_str() == Some(CLIENT_HOST)
        && is_under_path(url.path(), CLIENT_PATH)
}

/// Returns whether `url` is a Slack page that signs in to a workspace.
pub(crate) fn is_sign_in_url(url: &Url) -> bool {
    is_slack_url(url)
        && SIGN_IN_PATHS
            .iter()
            .any(|prefix| is_under_path(url.path(), prefix))
}

/// Returns whether `url` is an HTTPS page on `slack.com` or one of its subdomains.
pub(crate) fn is_slack_url(url: &Url) -> bool {
    url.scheme() == HTTPS
        && url.host_str().is_some_and(|host| {
            host == SLACK_DOMAIN
                || host
                    .strip_suffix(SLACK_DOMAIN)
                    .is_some_and(|prefix| prefix.ends_with('.'))
        })
}

/// Returns whether `path` is `prefix` or a path below it.
fn is_under_path(path: &str, prefix: &str) -> bool {
    path.strip_prefix(prefix)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(value: &str) -> Url {
        value.parse().unwrap()
    }

    #[test]
    fn client_url_constant_is_a_client_url() {
        assert!(is_client_url(&url(CLIENT_URL)));
    }

    #[test]
    fn is_client_url_accepts_client_paths_only() {
        let cases = [
            ("https://app.slack.com/client", true),
            ("https://app.slack.com/client/", true),
            ("https://app.slack.com/client/T1/C1", true),
            ("https://app.slack.com/clientele", false),
            ("https://app.slack.com/t/acme/login", false),
            ("http://app.slack.com/client", false),
            ("https://slack.com/client", false),
            ("https://app.slack.com.evil.example/client", false),
        ];
        for (value, expected) in cases {
            assert_eq!(is_client_url(&url(value)), expected, "{value}");
        }
    }

    #[test]
    fn is_slack_url_accepts_slack_and_its_subdomains_over_https() {
        let cases = [
            ("https://slack.com/signin", true),
            ("https://app.slack.com/client", true),
            ("https://acme.enterprise.slack.com/sso/saml", true),
            ("http://slack.com/signin", false),
            ("https://evilslack.com/", false),
            ("https://slack.com.evil.example/", false),
            ("https://accounts.google.com/", false),
        ];
        for (value, expected) in cases {
            assert_eq!(is_slack_url(&url(value)), expected, "{value}");
        }
    }

    #[test]
    fn is_sign_in_url_accepts_slack_sign_in_paths_only() {
        let cases = [
            ("https://slack.com/ssb/get-started?ssb_vid=1#/find", true),
            ("https://slack.com/ssb", true),
            ("https://seijikohara.slack.com/signin", true),
            ("https://slack.com/workspace-signin", true),
            ("https://slack.com/get-started#/createnew", true),
            ("https://slack.com/help/articles/1", false),
            ("https://slack.com/signinx", false),
            ("https://slack.com/ssbx", false),
            ("https://app.slack.com/client", false),
            ("https://example.com/signin", false),
            ("http://slack.com/signin", false),
        ];
        for (value, expected) in cases {
            assert_eq!(is_sign_in_url(&url(value)), expected, "{value}");
        }
    }
}
