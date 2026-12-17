//! Entry point of the tlack desktop application.

// Hides the console window of release builds on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tlack_lib::run();
}
