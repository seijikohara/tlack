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

const HTTPS: &str = "https";

/// Returns whether `url` shows the Slack web client, the only page with the Slack top bar.
pub(crate) fn is_client_url(url: &Url) -> bool {
    let path = url.path();
    url.scheme() == HTTPS
        && url.host_str() == Some(CLIENT_HOST)
        && (path == CLIENT_PATH
            || path
                .strip_prefix(CLIENT_PATH)
                .is_some_and(|rest| rest.starts_with('/')))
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
}
