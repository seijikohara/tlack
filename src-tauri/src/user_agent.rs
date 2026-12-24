//! User agent for the Slack webview.
//!
//! Slack refuses browsers that it does not support. The default `WKWebView` user agent has no
//! `Version/` or `Safari/` token, and Slack answers it with "We are no longer supporting this
//! browser". A Safari user agent needs `Version/26` or later (measured on 2026-12-17). Raise
//! `safari_version!` when Slack raises its minimum Safari version.

/// Operating systems with different user agent handling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TargetOs {
    MacOs,
    Linux,
    Windows,
}

impl TargetOs {
    /// Operating system that the binary was compiled for.
    pub(crate) const fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::MacOs
        } else if cfg!(windows) {
            Self::Windows
        } else {
            Self::Linux
        }
    }
}

/// Safari version that the user agent reports. Slack supports Safari 26 and later.
macro_rules! safari_version {
    () => {
        "26.0"
    };
}

const MACOS_USER_AGENT: &str = concat!(
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 ",
    "(KHTML, like Gecko) Version/",
    safari_version!(),
    " Safari/605.1.15"
);

const LINUX_USER_AGENT: &str = concat!(
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15 ",
    "(KHTML, like Gecko) Version/",
    safari_version!(),
    " Safari/605.1.15"
);

/// Returns the user agent to set for `os`, or `None` to keep the webview default.
///
/// `WebView2` on Windows reports a current Edge user agent, which Slack supports.
pub(crate) const fn user_agent_for(os: TargetOs) -> Option<&'static str> {
    match os {
        TargetOs::MacOs => Some(MACOS_USER_AGENT),
        TargetOs::Linux => Some(LINUX_USER_AGENT),
        TargetOs::Windows => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn webkit_user_agents_report_a_supported_safari_version() {
        let expected_version = concat!("Version/", safari_version!(), " Safari/605.1.15");
        for os in [TargetOs::MacOs, TargetOs::Linux] {
            let user_agent = user_agent_for(os).unwrap();
            assert!(user_agent.ends_with(expected_version), "{user_agent}");
            assert!(user_agent.contains("AppleWebKit/605.1.15"), "{user_agent}");
        }
    }

    #[test]
    fn safari_version_meets_the_slack_minimum() {
        let major: u32 = safari_version!()
            .split('.')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert!(major >= 26);
    }

    #[test]
    fn windows_keeps_the_webview2_default() {
        assert_eq!(user_agent_for(TargetOs::Windows), None);
    }

    #[test]
    fn macos_user_agent_names_macintosh() {
        assert!(
            user_agent_for(TargetOs::MacOs)
                .unwrap()
                .contains("Macintosh")
        );
    }
}
