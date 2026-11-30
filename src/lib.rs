#[cfg(any(windows, target_os = "linux"))]
mod icon;
pub mod tray;

pub use tray::{
    TrayClickAction, TrayClickKind, TrayClickPolicy, TrayDotColor, TrayEvent, TrayHandle,
    TrayMenuItem, TrayMenuItemRole, TrayMenuTrailing, TrayState, TrayToggleType,
};
