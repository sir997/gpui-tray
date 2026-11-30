use gpui::{App, AsyncApp, Image, MouseButton, Point};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

pub(crate) type TrayEventCallback = Box<dyn FnMut(TrayEvent, &mut App) + Send + 'static>;
pub(crate) type TrayEventCallbackSlot = Arc<Mutex<Option<TrayEventCallback>>>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TrayToggleType {
    Checkbox(bool),
    Radio(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayMenuItemRole {
    Standard,
    Info,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayDotColor {
    Gray,
    Green,
    Red,
    Yellow,
    Blue,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrayMenuTrailing {
    Text(String),
    Dot(TrayDotColor),
}

/// Item used to describe a tray context menu.
#[derive(Clone, Debug, PartialEq)]
pub enum TrayMenuItem {
    Separator {
        label: Option<String>,
        visible: bool,
    },
    Submenu {
        id: Option<String>,
        label: String,
        trailing: Option<TrayMenuTrailing>,
        enabled: bool,
        visible: bool,
        role: TrayMenuItemRole,
        toggle_type: Option<TrayToggleType>,
        children: Vec<TrayMenuItem>,
    },
}

impl TrayMenuItem {
    pub fn separator() -> Self {
        Self::Separator {
            label: None,
            visible: true,
        }
    }

    pub fn labeled_separator(label: impl Into<String>) -> Self {
        Self::Separator {
            label: Some(label.into()),
            visible: true,
        }
    }

    pub fn menu(
        id: impl Into<String>,
        label: impl Into<String>,
        children: Vec<TrayMenuItem>,
    ) -> Self {
        Self::Submenu {
            id: Some(id.into()),
            label: label.into(),
            trailing: None,
            enabled: true,
            visible: true,
            role: TrayMenuItemRole::Standard,
            toggle_type: None,
            children,
        }
    }

    pub fn checkbox(id: impl Into<String>, label: impl Into<String>, checked: bool) -> Self {
        Self::Submenu {
            id: Some(id.into()),
            label: label.into(),
            trailing: None,
            enabled: true,
            visible: true,
            role: TrayMenuItemRole::Standard,
            toggle_type: Some(TrayToggleType::Checkbox(checked)),
            children: Vec::new(),
        }
    }

    pub fn radio(id: impl Into<String>, label: impl Into<String>, checked: bool) -> Self {
        Self::Submenu {
            id: Some(id.into()),
            label: label.into(),
            trailing: None,
            enabled: true,
            visible: true,
            role: TrayMenuItemRole::Standard,
            toggle_type: Some(TrayToggleType::Radio(checked)),
            children: Vec::new(),
        }
    }

    pub fn label(label: impl Into<String>) -> Self {
        Self::info(label)
    }

    pub fn info(label: impl Into<String>) -> Self {
        Self::Submenu {
            id: None,
            label: label.into(),
            trailing: None,
            enabled: false,
            visible: true,
            role: TrayMenuItemRole::Info,
            toggle_type: None,
            children: Vec::new(),
        }
    }

    /// Sets right-aligned trailing text on this menu item.
    ///
    /// On macOS, uses a right-aligned `NSTextTab` in `attributedTitle` aligned to the menu's
    /// widest label. Passing an empty string clears the trailing item.
    pub fn trailing_text(mut self, text: impl Into<String>) -> Self {
        if let Self::Submenu { trailing, .. } = &mut self {
            let text = text.into();
            *trailing = (!text.is_empty()).then_some(TrayMenuTrailing::Text(text));
        }
        self
    }

    /// Sets a right-aligned native semantic status dot on this menu item.
    pub fn status_dot(mut self, color: TrayDotColor) -> Self {
        if let Self::Submenu { trailing, .. } = &mut self {
            *trailing = Some(TrayMenuTrailing::Dot(color));
        }
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        if let Self::Submenu {
            enabled: item_enabled,
            ..
        } = &mut self
        {
            *item_enabled = enabled;
        }
        self
    }

    pub fn visible(mut self, visible: bool) -> Self {
        match &mut self {
            Self::Separator {
                visible: item_visible,
                ..
            } => *item_visible = visible,
            Self::Submenu {
                visible: item_visible,
                ..
            } => *item_visible = visible,
        }
        self
    }

    pub(crate) fn menu_event_id(&self) -> Option<&str> {
        match self {
            Self::Separator { .. } => None,
            Self::Submenu {
                id,
                enabled,
                role,
                children,
                ..
            } if *enabled && *role == TrayMenuItemRole::Standard && children.is_empty() => {
                id.as_deref()
            }
            Self::Submenu { .. } => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayClickAction {
    EmitEvent,
    OpenMenu,
    Ignore,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayClickKind {
    Single,
    Double,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrayClickPolicy {
    pub left: TrayClickAction,
    pub right: TrayClickAction,
    pub double_click: TrayClickAction,
}

impl TrayClickPolicy {
    pub fn platform_default() -> Self {
        Self::default()
    }

    pub fn left(mut self, action: TrayClickAction) -> Self {
        self.left = action;
        self
    }

    pub fn right(mut self, action: TrayClickAction) -> Self {
        self.right = action;
        self
    }

    pub fn double_click(mut self, action: TrayClickAction) -> Self {
        self.double_click = action;
        self
    }
}

impl Default for TrayClickPolicy {
    fn default() -> Self {
        #[cfg(target_os = "macos")]
        {
            Self {
                left: TrayClickAction::OpenMenu,
                right: TrayClickAction::OpenMenu,
                double_click: TrayClickAction::OpenMenu,
            }
        }

        #[cfg(not(target_os = "macos"))]
        {
            Self {
                left: TrayClickAction::EmitEvent,
                right: TrayClickAction::OpenMenu,
                double_click: TrayClickAction::EmitEvent,
            }
        }
    }
}

#[derive(Clone, Debug)]
pub enum TrayEvent {
    TrayClick {
        button: MouseButton,
        kind: TrayClickKind,
        position: Point<i32>,
    },
    Scroll {
        scroll_detal: Point<i32>,
    },
    MenuClick {
        id: String,
    },
}

#[derive(Clone)]
pub struct TrayState {
    #[cfg(target_os = "macos")]
    pub(crate) attributed_title: Option<(
        objc2::rc::Retained<objc2_foundation::NSAttributedString>,
        f64,
    )>,
    pub(crate) visible: bool,
    pub(crate) icon: Option<Rc<Image>>,
    pub(crate) icon_size: f64,
    pub(crate) icon_template: bool,
    pub(crate) title: String,
    pub(crate) tooltip: String,
    pub(crate) description: String,
    pub(crate) submenus: Vec<TrayMenuItem>,
    pub(crate) click_policy: TrayClickPolicy,
}

impl TrayState {
    pub fn new() -> Self {
        Self {
            #[cfg(target_os = "macos")]
            attributed_title: None,
            visible: true,
            icon: None,
            icon_size: 18.0,
            icon_template: true,
            title: String::new(),
            tooltip: String::new(),
            description: String::new(),
            submenus: Vec::new(),
            click_policy: TrayClickPolicy::default(),
        }
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    pub fn icon(mut self, icon: impl Into<Image>) -> Self {
        self.icon = Some(Rc::new(icon.into()));
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// Sets a styled macOS title and fixed total width, including the icon.
    #[cfg(target_os = "macos")]
    pub fn attributed_title(
        mut self,
        title: objc2::rc::Retained<objc2_foundation::NSAttributedString>,
        width: f64,
    ) -> Self {
        assert!(width.is_finite() && width > 0.0);
        self.attributed_title = Some((title, width));
        self
    }

    /// macOS: fit the icon inside a square of this size in logical points.
    /// Defaults to 18pt. Source pixels are retained for Retina displays.
    /// Panics if the size is not finite and positive. Other platforms ignore it.
    pub fn icon_size(mut self, points: f64) -> Self {
        assert!(
            points.is_finite() && points > 0.0,
            "icon size must be finite and positive"
        );
        self.icon_size = points;
        self
    }

    /// macOS: let AppKit tint the alpha mask for the current appearance.
    /// Defaults to true. Set false to preserve colored artwork.
    pub fn icon_template(mut self, template: bool) -> Self {
        self.icon_template = template;
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = tooltip.into();
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    pub fn submenu(mut self, submenu: TrayMenuItem) -> Self {
        self.submenus.push(submenu);
        self
    }

    pub fn click_policy(mut self, click_policy: TrayClickPolicy) -> Self {
        self.click_policy = click_policy;
        self
    }
}

impl Default for TrayState {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone)]
pub(crate) struct VersionedTrayState {
    pub(crate) version: u64,
    pub(crate) state: TrayState,
}

#[derive(Clone)]
pub(crate) struct TrayRuntimeState {
    pub(crate) desired_state: Option<VersionedTrayState>,
    pub(crate) applied_state: Option<VersionedTrayState>,
    pub(crate) flush_scheduled: bool,
    pub(crate) flushing: bool,
    next_version: u64,
}

impl TrayRuntimeState {
    pub(crate) fn new(initial: TrayState) -> Self {
        let mut runtime = Self {
            desired_state: None,
            applied_state: None,
            flush_scheduled: false,
            flushing: false,
            next_version: 1,
        };
        let _ = runtime.set_desired_state(initial);
        runtime
    }

    pub(crate) fn set_desired_state(&mut self, state: TrayState) -> bool {
        let version = self.next_version;
        self.next_version = self.next_version.saturating_add(1);
        self.desired_state = Some(VersionedTrayState { version, state });
        self.request_flush()
    }

    pub(crate) fn request_flush(&mut self) -> bool {
        if self.flush_scheduled {
            return false;
        }
        self.flush_scheduled = true;
        true
    }

    pub(crate) fn try_begin_flush(&mut self) -> Option<VersionedTrayState> {
        if self.flushing || !self.flush_scheduled {
            return None;
        }
        let desired = self.desired_state.clone()?;
        self.flushing = true;
        self.flush_scheduled = false;
        Some(desired)
    }

    pub(crate) fn finish_flush(&mut self, applied_state: VersionedTrayState) -> bool {
        self.applied_state = Some(applied_state.clone());
        self.flushing = false;

        if self.flush_scheduled {
            return true;
        }

        self.desired_state
            .as_ref()
            .map(|desired| desired.version != applied_state.version)
            .unwrap_or(false)
    }

    pub(crate) fn abort_flush(&mut self) {
        self.flushing = false;
        self.flush_scheduled = false;
    }

    pub(crate) fn has_pending_flush(&self) -> bool {
        self.flush_scheduled
    }
}

#[cfg(target_os = "macos")]
mod tray_macos;

#[cfg(windows)]
mod tray_windows;

#[cfg(target_os = "linux")]
mod tray_linux;

#[cfg(target_os = "macos")]
pub use tray_macos::TrayHandle;

#[cfg(windows)]
pub use tray_windows::TrayHandle;

#[cfg(target_os = "linux")]
pub use tray_linux::TrayHandle;

#[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
#[derive(Clone, Default)]
pub struct TrayHandle;

#[cfg(target_os = "macos")]
pub fn set_up_tray(
    cx: &mut App,
    async_app: AsyncApp,
    initial: TrayState,
    on_event: impl FnMut(TrayEvent, &mut App) + Send + 'static,
) -> anyhow::Result<TrayHandle> {
    tray_macos::set_up_tray(cx, async_app, initial, Box::new(on_event))
}

#[cfg(windows)]
pub fn set_up_tray(
    cx: &mut App,
    async_app: AsyncApp,
    initial: TrayState,
    on_event: impl FnMut(TrayEvent, &mut App) + Send + 'static,
) -> anyhow::Result<TrayHandle> {
    tray_windows::set_up_tray(cx, async_app, initial, Box::new(on_event))
}

#[cfg(target_os = "linux")]
pub fn set_up_tray(
    cx: &mut App,
    async_app: AsyncApp,
    initial: TrayState,
    on_event: impl FnMut(TrayEvent, &mut App) + Send + 'static,
) -> anyhow::Result<TrayHandle> {
    tray_linux::set_up_tray(cx, async_app, initial, Box::new(on_event))
}

#[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
pub fn set_up_tray(
    _cx: &mut App,
    _async_app: AsyncApp,
    _initial: TrayState,
    _on_event: impl FnMut(TrayEvent, &mut App) + Send + 'static,
) -> anyhow::Result<TrayHandle> {
    Ok(TrayHandle)
}

#[cfg(test)]
mod tests {
    use super::{TrayRuntimeState, TrayState};

    #[test]
    fn icon_options_have_retina_safe_defaults() {
        let state = TrayState::new();
        assert_eq!(state.icon_size, 18.0);
        assert!(state.icon_template);
        let changed = state.icon_size(20.0).icon_template(false).clone();
        assert_eq!(changed.icon_size, 20.0);
        assert!(!changed.icon_template);
    }

    #[test]
    #[should_panic(expected = "icon size must be finite and positive")]
    fn rejects_invalid_icon_size() {
        TrayState::new().icon_size(f64::NAN);
    }

    #[test]
    fn tray_state_clones_builder_data() {
        let state = TrayState::new()
            .title("hello")
            .tooltip("tip")
            .visible(false);
        let cloned = state.clone();

        assert!(!cloned.visible);
        assert_eq!(cloned.title, "hello");
        assert_eq!(cloned.tooltip, "tip");
    }

    #[test]
    fn latest_state_wins_after_multiple_updates() {
        let mut runtime = TrayRuntimeState::new(TrayState::new().title("A"));
        let _ = runtime.set_desired_state(TrayState::new().title("B"));
        let flushing = runtime.try_begin_flush().expect("pending flush");

        assert_eq!(flushing.state.title, "B");
        assert!(!runtime.flush_scheduled);
        assert!(runtime.flushing);
    }

    #[test]
    fn state_changes_during_flush_schedule_follow_up() {
        let mut runtime = TrayRuntimeState::new(TrayState::new().title("A"));
        let flushing = runtime.try_begin_flush().expect("pending flush");
        let _ = runtime.set_desired_state(TrayState::new().title("B"));

        assert!(runtime.finish_flush(flushing));

        let follow_up = runtime.try_begin_flush().expect("follow-up flush");
        assert_eq!(follow_up.state.title, "B");
    }

    #[test]
    fn menu_item_trailing_sets_dot_and_clears_empty_text() {
        let item = super::TrayMenuItem::menu("helper", "Helper", vec![])
            .status_dot(super::TrayDotColor::Green);
        assert!(matches!(
            item,
            super::TrayMenuItem::Submenu {
                trailing: Some(super::TrayMenuTrailing::Dot(super::TrayDotColor::Green)),
                ..
            }
        ));
        let cleared = item.trailing_text("");
        assert!(matches!(
            cleared,
            super::TrayMenuItem::Submenu { trailing: None, .. }
        ));
    }

    #[test]
    fn aborting_flush_requeues_work() {
        let mut runtime = TrayRuntimeState::new(TrayState::new().title("A"));
        let _ = runtime.try_begin_flush().expect("pending flush");

        runtime.abort_flush();

        assert!(!runtime.has_pending_flush());
        assert!(!runtime.flushing);
        assert!(runtime.set_desired_state(TrayState::new().title("retry")));
        assert_eq!(runtime.try_begin_flush().unwrap().state.title, "retry");
    }
}
