//! Initialization script injected into every main-frame page of the main window.
//!
//! The script is the TypeScript bundle from `src/` (built by `bun run build`) preceded by a
//! prelude that defines the configuration global. `src/config.ts` reads and deletes the global.

use serde::Serialize;

use crate::error::Result;
use crate::user_agent::TargetOs;

/// Bundle built from `src/index.ts`. `build.rs` fails when the file is missing.
const BUNDLE: &str = include_str!("../../dist/tlack-inject.js");

/// Global variable that the prelude defines. Keep it in sync with `CONFIG_GLOBAL` in
/// `src/config.ts`.
const CONFIG_GLOBAL: &str = "__TLACK_CONFIG__";

/// Configuration passed to the injected script. Mirrors `TlackConfig` in `src/config.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InjectConfig {
    platform: &'static str,
    integrate_title_bar: bool,
    traffic_light_inset: f64,
}

impl InjectConfig {
    /// Configuration for `os`. The title bar is integrated on macOS only.
    pub(crate) const fn for_os(os: TargetOs, traffic_light_inset: f64) -> Self {
        match os {
            TargetOs::MacOs => Self {
                platform: "macos",
                integrate_title_bar: true,
                traffic_light_inset,
            },
            TargetOs::Windows => Self {
                platform: "windows",
                integrate_title_bar: false,
                traffic_light_inset: 0.0,
            },
            TargetOs::Linux => Self {
                platform: "linux",
                integrate_title_bar: false,
                traffic_light_inset: 0.0,
            },
        }
    }
}

/// Builds the initialization script for `config`.
pub(crate) fn initialization_script(config: &InjectConfig) -> Result<String> {
    let json = serde_json::to_string(config)?;
    Ok(format!("window.{CONFIG_GLOBAL} = {json};\n{BUNDLE}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_defines_the_configuration_before_the_bundle() {
        let config = InjectConfig::for_os(TargetOs::MacOs, 76.0);

        let script = initialization_script(&config).unwrap();

        let prelude = script.lines().next().unwrap();
        assert_eq!(
            prelude,
            r#"window.__TLACK_CONFIG__ = {"platform":"macos","integrateTitleBar":true,"trafficLightInset":76.0};"#
        );
        assert!(script.ends_with(BUNDLE));
    }

    #[test]
    fn bundle_reads_the_same_global() {
        assert!(BUNDLE.contains(CONFIG_GLOBAL));
    }

    #[test]
    fn title_bar_integration_is_macos_only() {
        assert!(InjectConfig::for_os(TargetOs::MacOs, 76.0).integrate_title_bar);
        for os in [TargetOs::Windows, TargetOs::Linux] {
            let config = InjectConfig::for_os(os, 76.0);
            assert!(!config.integrate_title_bar);
            assert!(config.traffic_light_inset.abs() < f64::EPSILON);
        }
    }
}
