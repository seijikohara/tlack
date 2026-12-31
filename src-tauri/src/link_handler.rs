//! Application that the system opens `slack://` links with.
//!
//! Tlack changes the application only after a click on the menu item, so that it does not take the
//! links from the official Slack app on its own. The system keeps the choice, and the user can change it elsewhere.
//! Tlack therefore reads it when it needs it, and never stores it in its own settings.
//! On Linux, the startup repeats an earlier choice of Tlack, because the path of Tlack can change.

#[cfg(target_os = "linux")]
pub(crate) use linux::DesktopEntry as SystemLinkHandler;
#[cfg(target_os = "macos")]
pub(crate) use macos::Workspace as SystemLinkHandler;

#[cfg(any(target_os = "linux", test))]
use std::sync::{Mutex, PoisonError};

use crate::error::Result;

/// Receives the result of a change. macOS reports it later and on another thread.
pub(crate) type Report = Box<dyn Fn(Result<()>) + Send + Sync>;

/// The setting of the system. The tests replace it, so that they never change the real one.
pub(crate) trait LinkHandler {
    /// Returns whether the system opens `slack://` links with Tlack.
    fn is_tlack(&self) -> bool;

    /// Makes Tlack open `slack://` links.
    fn select_tlack(&self, report: Report);

    /// Returns `slack://` links to the official Slack app.
    fn release(&self, report: Report);
}

/// Makes Tlack open `slack://` links, or returns them to the official Slack app if Tlack opens
/// them.
pub(crate) fn toggle(handler: &impl LinkHandler, report: Report) {
    if handler.is_tlack() {
        handler.release(report);
    } else {
        handler.select_tlack(report);
    }
}

/// Registers Tlack again if Tlack opens `slack://` links, so that the system starts it from its
/// current path. An `AppImage` can move between two launches.
///
/// Changes nothing if the user did not select Tlack before.
#[cfg(any(target_os = "linux", test))]
pub(crate) fn refresh(handler: &impl LinkHandler, report: Report) {
    if handler.is_tlack() {
        handler.select_tlack(report);
    }
}

/// Runs `work`, which reads or changes the application for `slack://` links. macOS answers without
/// a delay, so `work` runs on the calling thread.
#[cfg(target_os = "macos")]
pub(crate) fn access(work: impl FnOnce() + Send + 'static) {
    work();
}

/// Runs `work`, which reads or changes the application for `slack://` links. Each access starts
/// `xdg-mime`, which would block the main thread.
#[cfg(target_os = "linux")]
pub(crate) fn access(work: impl FnOnce() + Send + 'static) {
    run_in_background(work);
}

/// Runs `work` outside the main thread. Only one `work` runs at a time, so that the menu never
/// shows an older state after a newer one.
#[cfg(any(target_os = "linux", test))]
fn run_in_background(work: impl FnOnce() + Send + 'static) {
    static RUNNING: Mutex<()> = Mutex::new(());
    tauri::async_runtime::spawn_blocking(move || {
        let _running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
        work();
    });
}

#[cfg(target_os = "macos")]
mod macos {
    use block2::RcBlock;
    use objc2_app_kit::NSWorkspace;
    use objc2_foundation::{NSBundle, NSError, NSString, NSURL};

    use super::{LinkHandler, Report};
    use crate::error::Error;
    use crate::slack;

    /// The default application of macOS for `slack://` links.
    #[derive(Debug, Clone, Copy)]
    pub(crate) struct Workspace;

    /// Makes the application at `application` open `slack://` links.
    fn select(application: &NSURL, report: Report) {
        let completion = RcBlock::new(move |error: *mut NSError| {
            report(if error.is_null() {
                Ok(())
            } else {
                Err(Error::LinkHandlerRejected)
            });
        });
        NSWorkspace::sharedWorkspace()
            .setDefaultApplicationAtURL_toOpenURLsWithScheme_completionHandler(
                application,
                &NSString::from_str(slack::LINK_SCHEME),
                Some(&completion),
            );
    }

    impl LinkHandler for Workspace {
        /// Compares the bundle identifiers, because the user can have several copies of Tlack.
        fn is_tlack(&self) -> bool {
            let link = NSString::from_str(&format!("{}://open", slack::LINK_SCHEME));
            let handler = NSURL::URLWithString(&link)
                .and_then(|link| NSWorkspace::sharedWorkspace().URLForApplicationToOpenURL(&link))
                .and_then(|application| NSBundle::bundleWithURL(&application))
                .and_then(|bundle| bundle.bundleIdentifier());
            handler.is_some() && handler == NSBundle::mainBundle().bundleIdentifier()
        }

        fn select_tlack(&self, report: Report) {
            select(&NSBundle::mainBundle().bundleURL(), report);
        }

        fn release(&self, report: Report) {
            let slack_app = NSWorkspace::sharedWorkspace()
                .URLForApplicationWithBundleIdentifier(&NSString::from_str(slack::APP_BUNDLE_ID));
            match slack_app {
                Some(application) => select(&application, report),
                None => report(Err(Error::SlackAppMissing)),
            }
        }
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use tauri::{AppHandle, Runtime};
    use tauri_plugin_deep_link::DeepLinkExt;

    use super::{LinkHandler, Report};
    use crate::slack;

    /// The desktop entry that the deep-link plugin writes for the user, and the default application
    /// of the desktop for `slack://` links.
    #[derive(Debug)]
    pub(crate) struct DesktopEntry<'a, R: Runtime>(pub(crate) &'a AppHandle<R>);

    impl<R: Runtime> LinkHandler for DesktopEntry<'_, R> {
        fn is_tlack(&self) -> bool {
            self.0
                .deep_link()
                .is_registered(slack::LINK_SCHEME)
                .unwrap_or_else(|error| {
                    log::warn!("failed to read the application for Slack links: {error}");
                    false
                })
        }

        fn select_tlack(&self, report: Report) {
            report(
                self.0
                    .deep_link()
                    .register(slack::LINK_SCHEME)
                    .map_err(Into::into),
            );
        }

        /// Removes Tlack only, so that the desktop selects the other application that declares the
        /// scheme.
        fn release(&self, report: Report) {
            report(
                self.0
                    .deep_link()
                    .unregister(slack::LINK_SCHEME)
                    .map_err(Into::into),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, mpsc};
    use std::thread;
    use std::time::Duration;

    use super::*;

    /// Declarations that `tauri build` merges into the bundle.
    const INFO_PLIST: &str = include_str!("../Info.plist");

    /// A change that a test requested.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Change {
        SelectTlack,
        Release,
    }

    /// Records the changes instead of applying them.
    struct FakeHandler {
        is_tlack: bool,
        succeeds: bool,
        changes: RefCell<Vec<Change>>,
    }

    impl FakeHandler {
        fn new(is_tlack: bool, succeeds: bool) -> Self {
            Self {
                is_tlack,
                succeeds,
                changes: RefCell::default(),
            }
        }

        fn record(&self, change: Change, report: &Report) {
            self.changes.borrow_mut().push(change);
            report(if self.succeeds {
                Ok(())
            } else {
                Err(std::io::Error::other("rejected").into())
            });
        }
    }

    impl LinkHandler for FakeHandler {
        fn is_tlack(&self) -> bool {
            self.is_tlack
        }

        fn select_tlack(&self, report: Report) {
            self.record(Change::SelectTlack, &report);
        }

        fn release(&self, report: Report) {
            self.record(Change::Release, &report);
        }
    }

    #[test]
    fn a_toggle_selects_tlack_or_releases_the_links() {
        let cases = [
            (false, true, Change::SelectTlack),
            (false, false, Change::SelectTlack),
            (true, true, Change::Release),
            (true, false, Change::Release),
        ];
        for (is_tlack, succeeds, expected) in cases {
            let handler = FakeHandler::new(is_tlack, succeeds);
            let (sender, results) = mpsc::channel();

            toggle(
                &handler,
                Box::new(move |result| sender.send(result.is_ok()).unwrap()),
            );

            assert_eq!(*handler.changes.borrow(), [expected]);
            assert_eq!(results.iter().collect::<Vec<_>>(), [succeeds]);
        }
    }

    #[test]
    fn a_refresh_registers_tlack_again_only_after_the_user_selected_it() {
        let cases = [
            (true, true, &[Change::SelectTlack][..], &[true][..]),
            (true, false, &[Change::SelectTlack], &[false]),
            (false, true, &[], &[]),
        ];
        for (is_tlack, succeeds, changes, reports) in cases {
            let handler = FakeHandler::new(is_tlack, succeeds);
            let (sender, results) = mpsc::channel();

            refresh(
                &handler,
                Box::new(move |result| sender.send(result.is_ok()).unwrap()),
            );

            assert_eq!(*handler.changes.borrow(), changes);
            assert_eq!(results.iter().collect::<Vec<_>>(), reports);
        }
    }

    #[test]
    fn background_work_runs_one_at_a_time_outside_the_calling_thread() {
        const WORK_COUNT: usize = 8;
        let caller = thread::current().id();
        let is_busy = Arc::new(AtomicBool::new(false));
        let (sender, results) = mpsc::channel();

        for _ in 0..WORK_COUNT {
            let is_busy = Arc::clone(&is_busy);
            let sender = sender.clone();
            run_in_background(move || {
                let overlaps = is_busy.swap(true, Ordering::SeqCst);
                thread::sleep(Duration::from_millis(2));
                is_busy.store(false, Ordering::SeqCst);
                sender
                    .send((overlaps, thread::current().id() == caller))
                    .unwrap();
            });
        }
        drop(sender);

        assert_eq!(
            results.iter().collect::<Vec<_>>(),
            [(false, false); WORK_COUNT]
        );
    }

    #[test]
    fn the_bundle_declares_the_scheme_as_an_alternate_handler() {
        let declaration = INFO_PLIST.split_once("CFBundleURLTypes").unwrap().1;

        assert!(declaration.contains(&format!("<string>{}</string>", crate::slack::LINK_SCHEME)));
        assert!(declaration.contains("<string>Alternate</string>"));
    }
}
