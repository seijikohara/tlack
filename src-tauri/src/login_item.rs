//! Login item that starts the application when the user logs in to macOS.
//!
//! macOS keeps the state, and the user can change it in System Settings. The application therefore
//! reads the state when it needs it, and never stores it in its own settings.

use smappservice_rs::{AppService, ServiceStatus, ServiceType};

use crate::error::Result;

/// What a click on the menu item does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Change {
    Register,
    Unregister,
    /// The login item needs an approval in System Settings. Only the user can give it.
    OpenSystemSettings,
}

/// Returns the change that turns the login item on or off. macOS reports `NotFound` until the
/// first registration.
const fn change_for(status: ServiceStatus) -> Change {
    match status {
        ServiceStatus::NotRegistered | ServiceStatus::NotFound => Change::Register,
        ServiceStatus::Enabled => Change::Unregister,
        ServiceStatus::RequiresApproval => Change::OpenSystemSettings,
    }
}

/// Returns whether macOS starts the application when the user logs in.
pub(crate) fn is_enabled() -> bool {
    AppService::new(ServiceType::MainApp).status() == ServiceStatus::Enabled
}

/// Turns the login item on or off, or opens System Settings if only the user can turn it on.
pub(crate) fn toggle() -> Result<()> {
    let service = AppService::new(ServiceType::MainApp);
    match change_for(service.status()) {
        Change::Register => service.register()?,
        Change::Unregister => service.unregister()?,
        Change::OpenSystemSettings => AppService::open_system_settings_login_items(),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_change_depends_on_the_status() {
        let cases = [
            (ServiceStatus::NotRegistered, Change::Register),
            (ServiceStatus::NotFound, Change::Register),
            (ServiceStatus::Enabled, Change::Unregister),
            (ServiceStatus::RequiresApproval, Change::OpenSystemSettings),
        ];
        for (status, expected) in cases {
            assert_eq!(change_for(status), expected, "{status}");
        }
    }
}
