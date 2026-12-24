//! Build script: checks the injected script bundle and generates the Tauri context.

use std::path::Path;
use std::process::ExitCode;

/// Bundle that `bun run build` writes and `src/inject.rs` embeds with `include_str!`.
const INJECT_BUNDLE: &str = "../dist/tlack-inject.js";

/// Application commands. `tauri-build` generates `allow-<command>` and `deny-<command>`
/// permissions for each command, with `_` replaced by `-`.
const APP_COMMANDS: &[&str] = &["notify"];

fn main() -> ExitCode {
    println!("cargo::rerun-if-changed={INJECT_BUNDLE}");
    if !Path::new(INJECT_BUNDLE).exists() {
        println!(
            "cargo::error=Missing {INJECT_BUNDLE}. Run `bun install` and `bun run build` in the \
             repository root first."
        );
        return ExitCode::FAILURE;
    }

    let attributes = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(APP_COMMANDS));
    match tauri_build::try_build(attributes) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            println!("cargo::error=tauri-build failed: {error:#}");
            ExitCode::FAILURE
        }
    }
}
