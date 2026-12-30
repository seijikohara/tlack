//! The version as the release tags write it.
//!
//! A release has a tag such as `v2027.01.05-1`. Semantic Versioning forbids leading zeros, so the
//! packages and `latest.json` contain `2027.1.5-1`. See `docs/release.md`.

/// Number of digits of the year in a release tag.
const YEAR_DIGITS: usize = 4;

/// Returns `version` in the form of the release tags: `2027.1.5-1` becomes `2027.01.05-1`.
///
/// A version without a date, such as the one of a development build, stays the same.
pub(crate) fn display_version(version: &str) -> String {
    let (date, number) = version.split_once('-').unwrap_or((version, ""));
    match date.split('.').collect::<Vec<_>>()[..] {
        [year, month, day] if year.len() == YEAR_DIGITS => {
            format!("{year}.{month:0>2}.{day:0>2}-{number}")
        }
        _ => version.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_have_two_digits_for_the_month_and_the_day() {
        let cases = [
            ("2027.1.5-1", "2027.01.05-1"),
            ("2027.10.20-12", "2027.10.20-12"),
            ("2027.1.5-0.nightly.7", "2027.01.05-0.nightly.7"),
        ];
        for (version, expected) in cases {
            assert_eq!(display_version(version), expected);
        }
    }

    #[test]
    fn versions_without_a_date_stay_the_same() {
        for version in ["0.0.0", "0.2.0", "0.2.0-nightly.11"] {
            assert_eq!(display_version(version), version);
        }
    }
}
