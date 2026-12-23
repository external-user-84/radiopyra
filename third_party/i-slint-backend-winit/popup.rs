// Copyright © 2026 Jakub Górny and contributors
// SPDX-License-Identifier: GPL-3.0-only

//! Menus in windows of their own.
//!
//! RadioPyra's addition to the backend (see RADIOPYRA.md). Where Slint draws
//! its menus itself (Linux), they were painted inside the program's window
//! and cut off at its edge. Slint's core can show a popup in a separate
//! window when the backend creates one; this file does that for menus on X11,
//! with unmanaged ("override redirect") windows, like GTK and Qt.
//!
//! On Wayland winit 0.30 has no popup windows: menus stay inside the window.
//! On Windows the system's own menus are used; with `SLINT_NO_MUDA` set, the
//! code here takes over, which allows trying it out there.

use super::*;
use i_slint_core::window::{PopupWindowLocation, WindowKind};
use winit::dpi::PhysicalPosition;

/// What a window knows about menus: its own place, if it is one, and the
/// menus opened from it (a submenu belongs to its parent menu's window).
pub(crate) struct PopupState {
    /// `None` for an ordinary window.
    parent: Option<Weak<WinitWindowAdapter>>,
    children: RefCell<Vec<Weak<WinitWindowAdapter>>>,
    /// Wanted position relative to the contents of the parent window.
    offset: Cell<Option<corelib::api::LogicalPosition>>,
    /// How far a menu taller than the screen is scrolled, in pixels.
    scroll: Cell<i32>,
}

impl PopupState {
    pub(super) fn new(parent: Weak<WinitWindowAdapter>) -> Self {
        Self {
            parent: (parent.strong_count() > 0).then_some(parent),
            children: Default::default(),
            offset: Cell::new(None),
            scroll: Cell::new(0),
        }
    }

    pub(super) fn parent(&self) -> Option<Rc<WinitWindowAdapter>> {
        self.parent.as_ref()?.upgrade()
    }
}

#[cfg(any(
    all(unix, not(target_vendor = "apple"), feature = "x11"),
    all(target_os = "windows", muda)
))]
fn plain_attributes() -> Option<WindowAttributes> {
    let attributes = WinitWindowAdapter::window_attributes().ok()?;
    Some(attributes.with_decorations(false).with_resizable(false))
}

/// Attributes of a menu window for `parent`, or `None` where menus have to
/// stay inside the window.
#[cfg(all(unix, not(target_vendor = "apple"), feature = "x11"))]
fn menu_window_attributes(parent: &winit::window::Window) -> Option<WindowAttributes> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use winit::platform::x11::{WindowAttributesExtX11, WindowType};
    if !matches!(
        parent.window_handle().ok()?.as_raw(),
        RawWindowHandle::Xlib(_) | RawWindowHandle::Xcb(_)
    ) {
        return None;
    }
    let attributes = plain_attributes()?;
    // Unmanaged: the window manager neither moves, decorates nor focuses it,
    // so the keyboard stays with the program's window.
    Some(attributes.with_override_redirect(true).with_x11_window_type(vec![WindowType::PopupMenu]))
}

#[cfg(all(target_os = "windows", muda))]
fn menu_window_attributes(parent: &winit::window::Window) -> Option<WindowAttributes> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use winit::platform::windows::WindowAttributesExtWindows;
    if !crate::muda::is_disabled() {
        return None;
    }
    let RawWindowHandle::Win32(handle) = parent.window_handle().ok()?.as_raw() else {
        return None;
    };
    let attributes = plain_attributes()?;
    Some(attributes.with_owner_window(handle.hwnd.get()).with_skip_taskbar(true).with_active(false))
}

#[cfg(not(any(
    all(unix, not(target_vendor = "apple"), feature = "x11"),
    all(target_os = "windows", muda)
)))]
fn menu_window_attributes(_parent: &winit::window::Window) -> Option<WindowAttributes> {
    None
}

/// Where to put a menu of `size` that should open at `at`, on a monitor with
/// the given corner and size: moved to the other side when it does not fit
/// (`other_side` for the left edge), and never beyond the monitor. A menu
/// taller than the monitor starts at its top, moved up by `scroll`.
fn place(
    at: (i32, i32),
    size: (i32, i32),
    corner: (i32, i32),
    monitor: (i32, i32),
    other_side: i32,
    submenu: bool,
    scroll: i32,
) -> (i32, i32) {
    let right = corner.0 + monitor.0;
    let bottom = corner.1 + monitor.1;
    let x = if at.0 + size.0 > right { other_side } else { at.0 };
    let x = x.min(right - size.0).max(corner.0);
    let y = if size.1 > monitor.1 {
        corner.1 - scroll.clamp(0, size.1 - monitor.1)
    } else if at.1 + size.1 <= bottom {
        at.1.max(corner.1)
    } else if !submenu && at.1 - size.1 >= corner.1 {
        at.1 - size.1
    } else {
        bottom - size.1
    };
    (x, y)
}

impl WinitWindowAdapter {
    pub(super) fn is_popup(&self) -> bool {
        self.popup.parent.is_some()
    }

    /// The adapter of a new window for a menu opened from this window.
    pub(super) fn create_popup_adapter(&self, kind: WindowKind) -> Option<Rc<Self>> {
        // Tooltips and the lists of combo boxes stay inside the window.
        if !matches!(kind, WindowKind::Menu) {
            return None;
        }
        let attributes = menu_window_attributes(&*self.winit_window()?)?;
        let renderer = crate::create_renderer(&self.shared_backend_data).ok()?;
        let adapter = Self::new(
            self.shared_backend_data.clone(),
            renderer,
            attributes,
            #[cfg(any(enable_accesskit, muda))]
            self.event_loop_proxy.clone(),
            #[cfg(all(muda, target_os = "macos"))]
            self.muda_enable_default_menu_bar,
            self.self_weak.clone(),
        );
        // The menu is measured before its window exists: that takes the
        // renderer's fonts and the scale factor.
        let as_dyn: Rc<dyn WindowAdapter> = adapter.clone();
        adapter.renderer().as_core_renderer().set_window_adapter(&as_dyn);
        adapter.window().dispatch_event(WindowEvent::ScaleFactorChanged {
            scale_factor: self.window().scale_factor(),
        });
        let mut children = self.popup.children.borrow_mut();
        children.retain(|child| child.strong_count() > 0);
        children.push(Rc::downgrade(&adapter));
        Some(adapter)
    }

    /// For a menu: remembers the position, which is relative to the parent
    /// window, and moves the window there. Returns false for other windows.
    pub(super) fn set_popup_position(&self, position: &corelib::api::WindowPosition) -> bool {
        if !self.is_popup() {
            return false;
        }
        self.popup.offset.set(Some(match position {
            corelib::api::WindowPosition::Physical(position) => {
                position.to_logical(self.window().scale_factor())
            }
            corelib::api::WindowPosition::Logical(position) => *position,
        }));
        self.move_popup();
        true
    }

    /// The size for a menu's window: never a fraction of a pixel less than
    /// the menu needs, which would shorten its longest text.
    pub(super) fn popup_size(&self, size: corelib::api::WindowSize) -> corelib::api::WindowSize {
        if !self.is_popup() {
            return size;
        }
        let scale_factor = self.window().scale_factor();
        let size = size.to_logical(scale_factor);
        let up = |v: f32| (v * scale_factor - 0.01).ceil().max(1.) as u32;
        corelib::api::PhysicalSize::new(up(size.width), up(size.height)).into()
    }

    /// Puts a menu's window where it belongs (after a change of its
    /// position, size or scrolling). Does nothing for other windows.
    pub(super) fn move_popup(&self) {
        if let Some((x, y)) = self.popup_place() {
            self.place_window(PhysicalPosition::new(x, y).into());
        }
    }

    fn popup_place(&self) -> Option<(i32, i32)> {
        let parent = self.popup.parent()?;
        let window = parent.winit_window()?;
        let origin = window.inner_position().ok()?;
        let offset = self.popup.offset.get()?;
        let scale_factor = self.window().scale_factor();
        let at = (
            origin.x + (offset.x * scale_factor).round() as i32,
            origin.y + (offset.y * scale_factor).round() as i32,
        );
        let size = self.size.get();
        let size = (size.width as i32, size.height as i32);
        let Some((corner, monitor)) = self.popup_monitor(at) else {
            return Some(at);
        };
        let submenu = parent.is_popup();
        let other_side = if submenu { origin.x } else { at.0 } - size.0;
        Some(place(at, size, corner, monitor, other_side, submenu, self.popup.scroll.get()))
    }

    /// Corner and size of the monitor with the point `at`, else of the one
    /// showing the parent window.
    fn popup_monitor(&self, at: (i32, i32)) -> Option<((i32, i32), (i32, i32))> {
        let window = self.popup.parent()?.winit_window()?;
        let area = |monitor: winit::monitor::MonitorHandle| {
            let (corner, size) = (monitor.position(), monitor.size());
            ((corner.x, corner.y), (size.width as i32, size.height as i32))
        };
        window
            .available_monitors()
            .map(area)
            .find(|((x, y), (w, h))| (*x..x + w).contains(&at.0) && (*y..y + h).contains(&at.1))
            .or_else(|| window.current_monitor().map(area))
            .filter(|(_, (w, h))| *w > 0 && *h > 0)
    }

    /// The menu window open on top of this one, if any.
    fn open_menu(&self) -> Option<Rc<Self>> {
        let runtime_window = WindowInner::from_pub(self.window());
        let popups = runtime_window.active_popups();
        let children = self.popup.children.borrow();
        popups.iter().rev().find_map(|popup| {
            let PopupWindowLocation::TopLevel(adapter) = &popup.location else { return None };
            children
                .iter()
                .filter_map(Weak::upgrade)
                .find(|child| std::ptr::addr_eq(Rc::as_ptr(child), Rc::as_ptr(adapter)))
        })
    }

    /// Closes the menu windows opened from this window.
    pub(super) fn close_popup_windows(&self) {
        let runtime_window = WindowInner::from_pub(self.window());
        let first = runtime_window
            .active_popups()
            .iter()
            .find(|popup| matches!(popup.location, PopupWindowLocation::TopLevel(..)))
            .map(|popup| popup.popup_id);
        if let Some(popup_id) = first {
            runtime_window.close_popup(popup_id);
        }
    }

    /// What menu windows change about a window's events. `Some` means the
    /// event has been dealt with.
    pub(super) fn popup_window_event(
        &self,
        event_loop: &ActiveEventLoop,
        event: &WinitWindowEvent,
    ) -> Option<Result<(), PlatformError>> {
        match event {
            // The menu's window never has the focus: keys arrive here.
            WinitWindowEvent::KeyboardInput { .. } => {
                let menu = self.open_menu()?;
                let window = menu.winit_window()?;
                Some(menu.dispatch_winit_window_event(event_loop, &window, event))
            }
            // Another program came to the front, or the window was moved
            // away from under its menu.
            WinitWindowEvent::Focused(false) | WinitWindowEvent::Moved(_)
                if cfg!(all(unix, not(target_vendor = "apple"))) && !self.is_popup() =>
            {
                self.close_popup_windows();
                None
            }
            // A menu taller than the screen moves up and down.
            WinitWindowEvent::MouseWheel { delta, .. } if self.is_popup() => {
                let window = self.winit_window()?;
                let at = window.outer_position().ok()?;
                let (_, monitor) = self.popup_monitor((at.x, at.y.max(0)))?;
                let hidden = self.size.get().height as i32 - monitor.1;
                if hidden <= 0 {
                    return None;
                }
                let step = match delta {
                    winit::event::MouseScrollDelta::LineDelta(_, lines) => {
                        lines * 60. * self.window().scale_factor()
                    }
                    winit::event::MouseScrollDelta::PixelDelta(pixels) => pixels.y as f32,
                };
                let scroll = (self.popup.scroll.get() - step.round() as i32).clamp(0, hidden);
                self.popup.scroll.set(scroll);
                self.move_popup();
                Some(Ok(()))
            }
            _ => None,
        }
    }
}
