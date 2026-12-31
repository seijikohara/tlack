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

/// Scheme of the links that open a page in a Slack client.
pub(crate) const LINK_SCHEME: &str = "slack";

/// Bundle identifier of the official Slack app for macOS.
#[cfg(target_os = "macos")]
pub(crate) const APP_BUNDLE_ID: &str = "com.tinyspeck.slackmacgap";

/// First letters of the identifiers of workspaces and Enterprise organizations.
const TEAM_PREFIXES: &[u8] = b"TE";

/// First letters of the identifiers of channels, private channels, and direct messages.
const CHANNEL_PREFIXES: &[u8] = b"CGD";

/// First letters of the identifiers of people.
const USER_PREFIXES: &[u8] = b"UW";

/// First letter of the identifiers of files.
const FILE_PREFIXES: &[u8] = b"F";

/// First letter of the identifiers of apps.
const APP_PREFIXES: &[u8] = b"A";

/// Longest identifier in characters that a link may contain. The limit keeps oversized input out
/// of the page URL.
const MAX_ID_LENGTH: usize = 32;

/// Returns the page of the web client that a `slack://` link names. Links come from other
/// applications and web pages, so only the forms that Slack documents name a page:
/// <https://docs.slack.dev/interactivity/deep-linking>.
///
/// `slack://open` without a workspace names no page, because the main window always shows the
/// client.
pub(crate) fn client_url_for_link(link: &Url) -> Option<Url> {
    if link.scheme() != LINK_SCHEME || !matches!(link.path(), "" | "/") {
        return None;
    }
    let team = link_id(link, "team", TEAM_PREFIXES)?;
    let id = |prefixes| link_id(link, "id", prefixes);
    let page = match link.host_str()? {
        "open" => team,
        "channel" => format!("{team}/{}", id(CHANNEL_PREFIXES)?),
        "user" => format!("{team}/{}", id(USER_PREFIXES)?),
        "file" => format!("{team}/unified-files/file/{}", id(FILE_PREFIXES)?),
        "app" => format!("{team}/{}", id(APP_PREFIXES)?),
        _ => return None,
    };
    let url = format!("{CLIENT_URL}/{page}").parse().ok()?;
    is_client_url(&url).then_some(url)
}

/// Returns the query parameter `name` of `link` if it occurs once and is an identifier that
/// starts with one of `prefixes`.
fn link_id(link: &Url, name: &str, prefixes: &[u8]) -> Option<String> {
    let mut values = link
        .query_pairs()
        .filter_map(|(key, value)| (key == name).then_some(value));
    let id = values.next()?;
    (values.next().is_none() && is_id(&id, prefixes)).then(|| id.into_owned())
}

/// Returns whether `value` is a Slack identifier: one of `prefixes`, and then uppercase letters
/// and digits.
fn is_id(value: &str, prefixes: &[u8]) -> bool {
    value.len() <= MAX_ID_LENGTH
        && value.as_bytes().split_first().is_some_and(|(first, rest)| {
            prefixes.contains(first)
                && !rest.is_empty()
                && rest
                    .iter()
                    .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
        })
}

/// Returns whether `url` shows the Slack web client, the only page with the Slack top bar.
pub(crate) fn is_client_url(url: &Url) -> bool {
    url.scheme() == HTTPS
        && url.host_str() == Some(CLIENT_HOST)
        && is_under_path(url.path(), CLIENT_PATH)
}

/// Returns whether a window with the URL `current` already shows `page`, the page of a link. Every
/// page of a workspace shows the workspace. A window without a readable URL shows no page.
///
/// The query and the fragment do not matter, because [`client_url_for_link`] never sets them.
pub(crate) fn shows_page(current: Option<&Url>, page: &Url) -> bool {
    let Some(current) = current else {
        return false;
    };
    let current_path = current.path().trim_end_matches('/');
    let page_path = page.path().trim_end_matches('/');
    let is_workspace = page_path
        .rsplit_once('/')
        .is_some_and(|(parent, _)| parent == CLIENT_PATH);
    current.origin() == page.origin()
        && if is_workspace {
            is_under_path(current_path, page_path)
        } else {
            current_path == page_path
        }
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

    #[test]
    fn documented_links_name_a_page_of_the_client() {
        let cases = [
            ("slack://open?team=T12345", "T12345"),
            ("slack://open?team=E0123ABCD", "E0123ABCD"),
            (
                "slack://channel?team=T0123ABCD&id=C123ABC456",
                "T0123ABCD/C123ABC456",
            ),
            (
                "slack://channel?id=G123ABC456&team=T0123ABCD",
                "T0123ABCD/G123ABC456",
            ),
            (
                "slack://channel/?team=T0123ABCD&id=D123ABC456",
                "T0123ABCD/D123ABC456",
            ),
            (
                "slack://user?team=T0123ABCD&id=U123ABC456",
                "T0123ABCD/U123ABC456",
            ),
            (
                "slack://user?team=T0123ABCD&id=W123ABC456",
                "T0123ABCD/W123ABC456",
            ),
            (
                "slack://file?team=T0123ABCD&id=F123ABC456",
                "T0123ABCD/unified-files/file/F123ABC456",
            ),
            (
                "slack://app?team=T0123ABCD&id=A123ABC456",
                "T0123ABCD/A123ABC456",
            ),
            (
                "slack://app?team=T0123ABCD&id=A123ABC456&tab=home",
                "T0123ABCD/A123ABC456",
            ),
        ];
        for (link, page) in cases {
            let target = client_url_for_link(&url(link)).unwrap_or_else(|| panic!("{link}"));

            assert_eq!(target.as_str(), format!("{CLIENT_URL}/{page}"), "{link}");
            assert!(is_client_url(&target), "{link}");
        }
    }

    #[test]
    fn a_page_is_shown_when_the_window_already_has_it() {
        const TEAM: &str = "https://app.slack.com/client/T0123ABCD";
        const CHANNEL: &str = "https://app.slack.com/client/T0123ABCD/C123ABC456";
        let cases = [
            // The same page.
            (Some(CHANNEL), CHANNEL, true),
            (
                Some("https://app.slack.com/client/T0123ABCD/C123ABC456/"),
                CHANNEL,
                true,
            ),
            (
                Some("https://app.slack.com/client/T0123ABCD/C123ABC456?cdn_fallback=1#top"),
                CHANNEL,
                true,
            ),
            // Every page of a workspace shows the workspace.
            (Some(TEAM), TEAM, true),
            (Some(CHANNEL), TEAM, true),
            // Other pages.
            (
                Some("https://app.slack.com/client/T0123ABCD/C456ABC123"),
                CHANNEL,
                false,
            ),
            (
                Some("https://app.slack.com/client/T0123ABCD/C123ABC456/thread/C1-1"),
                CHANNEL,
                false,
            ),
            (Some(TEAM), CHANNEL, false),
            (
                Some("https://app.slack.com/client/T0123ABCDE/C123ABC456"),
                TEAM,
                false,
            ),
            (Some("https://app.slack.com/client"), TEAM, false),
            (
                Some("https://acme.slack.com/client/T0123ABCD/C123ABC456"),
                CHANNEL,
                false,
            ),
            // A URL that the webview does not report.
            (None, CHANNEL, false),
            (None, TEAM, false),
        ];
        for (current, page, expected) in cases {
            let current = current.map(url);

            assert_eq!(
                shows_page(current.as_ref(), &url(page)),
                expected,
                "{current:?} {page}"
            );
        }
    }

    #[test]
    fn other_links_name_no_page() {
        let long_id = format!(
            "slack://channel?team=T0123ABCD&id=C{}",
            "1".repeat(MAX_ID_LENGTH)
        );
        let cases = [
            // The window already shows the client, so the link needs no page.
            "slack://open",
            // Links that sign in contain a token.
            "slack://T0123ABCD/magic-login/1234-secret",
            "slack://magic-login?team=T0123ABCD&id=C123ABC456",
            "slack://share-file?team=T0123ABCD&id=F123ABC456",
            "slack://channel/magic-login?team=T0123ABCD&id=C123ABC456",
            "slack:channel?team=T0123ABCD&id=C123ABC456",
            "slack://channel",
            "slack://channel?team=T0123ABCD",
            "slack://channel?id=C123ABC456",
            "slack://app?id=A123ABC456",
            // Identifiers of another kind.
            "slack://channel?team=T0123ABCD&id=U123ABC456",
            "slack://channel?team=C123ABC456&id=C123ABC456",
            "slack://user?team=T0123ABCD&id=C123ABC456",
            "slack://file?team=T0123ABCD&id=A123ABC456",
            "slack://app?team=T0123ABCD&id=F123ABC456",
            // Values that are not identifiers.
            "slack://open?team=",
            "slack://open?team=T",
            "slack://open?team=acme",
            "slack://open?team=T0123abcd",
            "slack://channel?team=T0123ABCD&id=C123/../../signin",
            "slack://channel?team=T0123ABCD&id=C123%2F..%2F..%2Fsignin",
            "slack://channel?team=T0123ABCD&id=C123%3Fredir%3Dx",
            "slack://channel?team=T0123ABCD&id=C123%23x",
            "slack://channel?team=T0123ABCD&id=C123%0A",
            "slack://channel?team=T0123ABCD&id=C123ABC\u{ff14}",
            "slack://channel?team=T0123ABCD&id=@evil.example",
            &long_id,
            // Ambiguous links.
            "slack://open?team=T0123ABCD&team=T0456ABCD",
            "slack://channel?team=T0123ABCD&id=C123ABC456&id=C456ABC123",
            // Other schemes.
            "https://channel?team=T0123ABCD&id=C123ABC456",
            "https://app.slack.com/client/T0123ABCD",
            "file:///channel?team=T0123ABCD&id=C123ABC456",
        ];
        for link in cases {
            assert_eq!(client_url_for_link(&url(link)), None, "{link}");
        }
    }
}
