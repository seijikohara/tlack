//! Unread state from the Slack page title, shown as the Dock badge.
//!
//! The Slack page title has the form `<view> - <team> - N new items - Slack`. Older builds put
//! `(N)` or an unread marker such as `*` in front of the title. Parsing the title in Rust keeps
//! the badge working without granting the page any IPC permission.

use tauri::{Runtime, WebviewWindow};

/// Unread state of the Slack workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnreadState {
    /// Nothing is unread.
    None,
    /// Something is unread, but the title has no count.
    Unread,
    /// The number of new items (mentions and direct messages).
    Count(u32),
}

/// Segment separator in the Slack page title.
const SEGMENT_SEPARATOR: &str = " - ";

/// Suffixes of the title segment that carries the count, for example `3 new items`.
const NEW_ITEMS_SUFFIXES: &[&str] = &[" new items", " new item"];

/// Characters that Slack has used in front of the title to mark unread messages.
const UNREAD_MARKERS: &[char] = &['*', '•', '●'];

/// Dock label for [`UnreadState::Unread`] on macOS.
#[cfg(target_os = "macos")]
const UNREAD_BADGE_LABEL: &str = "•";

/// Parses the unread state from a Slack page title.
pub(crate) fn parse_unread(title: &str) -> UnreadState {
    let title = title.trim();
    let count = title
        .split(SEGMENT_SEPARATOR)
        .find_map(|segment| {
            let segment = segment.trim();
            NEW_ITEMS_SUFFIXES
                .iter()
                .find_map(|suffix| segment.strip_suffix(suffix))
        })
        .or_else(|| {
            title
                .strip_prefix('(')
                .and_then(|rest| rest.split_once(')'))
                .map(|(number, _)| number)
        })
        .filter(|number| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()))
        .map(str::parse::<u32>);
    match count {
        Some(Ok(0)) => UnreadState::None,
        Some(Ok(count)) => UnreadState::Count(count),
        // A count that does not fit in `u32` still means "unread".
        Some(Err(_)) => UnreadState::Unread,
        None if title.starts_with(UNREAD_MARKERS) => UnreadState::Unread,
        None => UnreadState::None,
    }
}

/// Shows `state` on the application icon. Windows has no badge API in Tauri, so the state is
/// not shown there.
pub(crate) fn apply_unread<R: Runtime>(window: &WebviewWindow<R>, state: UnreadState) {
    let result = match state {
        UnreadState::Count(count) => window.set_badge_count(Some(i64::from(count))),
        #[cfg(target_os = "macos")]
        UnreadState::Unread => window.set_badge_label(Some(UNREAD_BADGE_LABEL.to_owned())),
        #[cfg(target_os = "macos")]
        UnreadState::None => window.set_badge_count(None),
        // Only macOS can show a badge without a count.
        #[cfg(not(target_os = "macos"))]
        UnreadState::Unread | UnreadState::None => window.set_badge_count(None),
    };
    if let Err(error) = result {
        log::warn!("failed to update the badge: {error}");
    }
}

/// Handles a page title change: updates the window title and the badge.
pub(crate) fn handle_title_changed<R: Runtime>(window: &WebviewWindow<R>, title: &str) {
    if let Err(error) = window.set_title(title) {
        log::warn!("failed to update the window title: {error}");
    }
    apply_unread(window, parse_unread(title));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_unread_reads_the_new_items_segment() {
        let cases = [
            (
                "general (Channel) - Acme - 3 new items - Slack",
                UnreadState::Count(3),
            ),
            (
                "Alice (DM) - Acme - 1 new item - Slack",
                UnreadState::Count(1),
            ),
            (
                "general (Channel) - Acme - 0 new items - Slack",
                UnreadState::None,
            ),
            ("general (Channel) - Acme - Slack", UnreadState::None),
        ];
        for (title, expected) in cases {
            assert_eq!(parse_unread(title), expected, "{title}");
        }
    }

    #[test]
    fn parse_unread_reads_legacy_prefixes() {
        let cases = [
            ("(12) Slack | general | Acme", UnreadState::Count(12)),
            ("* Slack | general | Acme", UnreadState::Unread),
            ("• Slack | general", UnreadState::Unread),
            ("● Slack", UnreadState::Unread),
            ("Slack | general | Acme", UnreadState::None),
            ("(abc) Slack", UnreadState::None),
        ];
        for (title, expected) in cases {
            assert_eq!(parse_unread(title), expected, "{title}");
        }
    }

    #[test]
    fn parse_unread_treats_an_overflowing_count_as_unread() {
        assert_eq!(
            parse_unread("x - 99999999999 new items - Slack"),
            UnreadState::Unread
        );
    }

    #[test]
    fn parse_unread_ignores_empty_titles() {
        assert_eq!(parse_unread(""), UnreadState::None);
        assert_eq!(parse_unread("   "), UnreadState::None);
    }
}
