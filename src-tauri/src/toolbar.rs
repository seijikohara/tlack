//! Empty toolbar that centers the traffic lights in the Slack top bar on macOS.
//!
//! An empty `NSToolbar` with the unified compact style makes the title bar 40 points high, the
//! height of the Slack top bar, and AppKit itself places the traffic lights at its vertical center.
//! The custom position of `traffic_light_position` does not hold on macOS 26: AppKit moves the
//! buttons back after every resize, and tao reapplies the position only after title changes and
//! full screen. The toolbar has no items, so clicks in the title bar still reach the Slack page.

use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSTitlebarSeparatorStyle, NSToolbar, NSWindow, NSWindowToolbarStyle};
use objc2_foundation::NSString;
use tauri::{Runtime, WebviewWindow};

/// Identifier of the toolbar. AppKit derives the autosave name of the toolbar from it.
const TOOLBAR_IDENTIFIER: &str = "io.github.seijikohara.tlack.title-bar";

/// Adds the empty toolbar to `window` for the integrated title bar, or removes it for the
/// standard title bar. Must run on the main thread; does nothing elsewhere.
pub(crate) fn set_integrated_toolbar<R: Runtime>(window: &WebviewWindow<R>, integrated: bool) {
    let Some(main_thread) = MainThreadMarker::new() else {
        log::warn!("skipped a title bar toolbar change outside the main thread");
        return;
    };
    with_ns_window(window, |ns_window| {
        if integrated {
            let toolbar = NSToolbar::initWithIdentifier(
                NSToolbar::alloc(main_thread),
                &NSString::from_str(TOOLBAR_IDENTIFIER),
            );
            ns_window.setToolbar(Some(&toolbar));
            ns_window.setToolbarStyle(NSWindowToolbarStyle::UnifiedCompact);
            ns_window.setTitlebarSeparatorStyle(NSTitlebarSeparatorStyle::None);
        } else {
            ns_window.setToolbar(None);
        }
    });
}

/// Calls `f` with the `NSWindow` of `window`. Tauri exposes the window only as a raw pointer.
#[expect(
    unsafe_code,
    reason = "Tauri has no toolbar API and exposes the NSWindow only as a raw pointer."
)]
fn with_ns_window<R: Runtime>(window: &WebviewWindow<R>, f: impl FnOnce(&NSWindow)) {
    let pointer = match window.ns_window() {
        Ok(pointer) if !pointer.is_null() => pointer,
        Ok(_) => {
            log::warn!("the main window has no NSWindow");
            return;
        }
        Err(error) => {
            log::warn!("failed to get the NSWindow of the main window: {error}");
            return;
        }
    };
    // SAFETY: `pointer` is the non-null `NSWindow` that tao owns for `window`, which outlives this
    // call, and the caller runs on the main thread, where AppKit objects may be used. The
    // reference does not escape `f`.
    let ns_window = unsafe { &*pointer.cast::<NSWindow>() };
    f(ns_window);
}
