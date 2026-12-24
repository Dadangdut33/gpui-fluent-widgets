use super::info_bar::{InfoBarSeverity, info_bar_toast_card};
use crate::common::anim::{fluent_slide_in_x, fluent_slide_in_y};
use crate::common::theme::{DEFAULT_TOAST_DURATION_MS, FluentTheme, InfoBarPosition};
use gpui::*;

/// Configuration options for pushing a toast into [`InfoBarManager`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InfoBarOptions {
    /// Auto-close duration in milliseconds. `None` keeps the toast open until manually dismissed.
    pub duration_ms: Option<u64>,
    /// Show a live countdown progress bar along the bottom edge of the toast.
    pub show_progress: bool,
    /// Optional per-toast position override. `None` inherits [`FluentTheme::toast`]'s global position.
    pub position: Option<InfoBarPosition>,
}

impl Default for InfoBarOptions {
    fn default() -> Self {
        Self {
            duration_ms: Some(DEFAULT_TOAST_DURATION_MS),
            show_progress: true,
            position: None,
        }
    }
}

impl InfoBarOptions {
    pub fn timed(duration_ms: u64, show_progress: bool) -> Self {
        Self {
            duration_ms: Some(duration_ms.max(400)),
            show_progress,
            position: None,
        }
    }

    pub fn persistent() -> Self {
        Self {
            duration_ms: None,
            show_progress: false,
            position: None,
        }
    }

    pub fn from_theme(t: FluentTheme) -> Self {
        Self {
            duration_ms: t.toast.duration_ms,
            show_progress: t.toast.show_progress,
            position: None,
        }
    }

    pub fn with_position(mut self, position: InfoBarPosition) -> Self {
        self.position = Some(position);
        self
    }

    pub fn with_position_override(mut self, position: Option<InfoBarPosition>) -> Self {
        self.position = position;
        self
    }
}

/// Active queued toast notification entry managed by `InfoBarManager`.
#[derive(Debug, Clone)]
pub struct InfoBarEntry {
    pub id: u64,
    pub severity: InfoBarSeverity,
    pub title: String,
    pub content: String,
    pub created_at: std::time::Instant,
    pub duration_ms: Option<u64>,
    pub expires_at: Option<std::time::Instant>,
    pub show_progress: bool,
    /// Optional per-toast position override; `None` uses global `FluentTheme::toast.position`.
    pub position: Option<InfoBarPosition>,
}

impl InfoBarEntry {
    /// Returns remaining lifetime fraction in `0.0..=1.0`, or `None` if persistent.
    pub fn remaining_fraction(&self, now: std::time::Instant) -> Option<f32> {
        let dur_ms = self.duration_ms?;
        let exp = self.expires_at?;
        if now >= exp || dur_ms == 0 {
            return Some(0.0);
        }
        let rem_ms = exp.saturating_duration_since(now).as_secs_f32() * 1000.0;
        Some((rem_ms / dur_ms as f32).clamp(0.0, 1.0))
    }
}

/// Notification queue matching `InfoBarManager` with default auto-dismiss timeout,
/// optional bottom countdown progress bar, and manual dismissal by id.
#[derive(Debug)]
pub struct InfoBarManager {
    next_id: u64,
    default_duration_ms: Option<u64>,
    default_show_progress: bool,
    entries: Vec<InfoBarEntry>,
}

impl Default for InfoBarManager {
    fn default() -> Self {
        Self {
            next_id: 0,
            default_duration_ms: Some(DEFAULT_TOAST_DURATION_MS),
            default_show_progress: true,
            entries: Vec::new(),
        }
    }
}

impl InfoBarManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_default_duration_ms(&mut self, duration_ms: Option<u64>) {
        self.default_duration_ms = duration_ms.map(|ms| ms.max(400));
    }

    pub fn default_duration_ms(&self) -> Option<u64> {
        self.default_duration_ms
    }

    pub fn set_default_show_progress(&mut self, show: bool) {
        self.default_show_progress = show;
    }

    pub fn default_show_progress(&self) -> bool {
        self.default_show_progress
    }

    /// Pushes a toast using the manager's configured default timeout (4000ms) and progress bar.
    pub fn push_default(
        &mut self,
        severity: InfoBarSeverity,
        title: impl Into<String>,
        content: impl Into<String>,
    ) -> u64 {
        self.push_with_options(
            severity,
            title,
            content,
            InfoBarOptions {
                duration_ms: self.default_duration_ms,
                show_progress: self.default_show_progress,
                position: None,
            },
        )
    }

    /// Pushes a toast inheriting global [`FluentTheme::toast`] settings with an optional per-toast position override.
    pub fn push_with_theme(
        &mut self,
        t: FluentTheme,
        severity: InfoBarSeverity,
        title: impl Into<String>,
        content: impl Into<String>,
        position_override: Option<InfoBarPosition>,
    ) -> u64 {
        self.push_with_options(
            severity,
            title,
            content,
            InfoBarOptions::from_theme(t).with_position_override(position_override),
        )
    }

    /// Pushes a toast with explicit timeout (`None` for persistent) and default progress bar visibility.
    pub fn push(
        &mut self,
        severity: InfoBarSeverity,
        title: impl Into<String>,
        content: impl Into<String>,
        duration_ms: Option<u64>,
    ) -> u64 {
        self.push_with_options(
            severity,
            title,
            content,
            InfoBarOptions {
                duration_ms,
                show_progress: self.default_show_progress && duration_ms.is_some(),
                position: None,
            },
        )
    }

    /// Pushes a toast with full control over auto-close timeout, countdown progress bar, and position override.
    pub fn push_with_options(
        &mut self,
        severity: InfoBarSeverity,
        title: impl Into<String>,
        content: impl Into<String>,
        options: InfoBarOptions,
    ) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        let now = std::time::Instant::now();
        let dur = options.duration_ms.map(|ms| ms.max(400));
        let expires_at = dur.map(|ms| now + std::time::Duration::from_millis(ms));
        self.entries.push(InfoBarEntry {
            id,
            severity,
            title: title.into(),
            content: content.into(),
            created_at: now,
            duration_ms: dur,
            expires_at,
            show_progress: options.show_progress && dur.is_some(),
            position: options.position,
        });
        id
    }

    pub fn dismiss(&mut self, id: u64) {
        self.entries.retain(|e| e.id != id);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn has_active_timers(&self) -> bool {
        self.entries.iter().any(|e| e.expires_at.is_some())
    }

    /// Returns time until the next toast expires, useful for scheduling background auto-dismiss.
    pub fn next_expiry_delay(&self) -> Option<std::time::Duration> {
        let now = std::time::Instant::now();
        self.entries
            .iter()
            .filter_map(|e| e.expires_at)
            .min()
            .map(|exp| exp.saturating_duration_since(now))
    }

    pub fn prune_expired(&mut self) -> bool {
        let now = std::time::Instant::now();
        let before = self.entries.len();
        self.entries
            .retain(|e| e.expires_at.is_none_or(|exp| exp > now));
        self.entries.len() != before
    }

    pub fn items(&self) -> &[InfoBarEntry] {
        &self.entries
    }
}

/// Renders floating stacks of active `InfoBarManager` entries using `t.toast.position` as the
/// global default anchor while respecting each toast's optional per-toast `position` override.
pub fn info_bar_overlay_themed(
    t: FluentTheme,
    manager: &InfoBarManager,
    on_dismiss: impl Fn(&u64, &mut Window, &mut App) + 'static,
) -> Div {
    info_bar_overlay(t, manager, t.toast.position, on_dismiss)
}

/// Renders anchored floating stacks of active `InfoBarManager` entries, complete with
/// optional animated bottom countdown progress bars and per-toast position overrides.
pub fn info_bar_overlay(
    t: FluentTheme,
    manager: &InfoBarManager,
    default_position: InfoBarPosition,
    on_dismiss: impl Fn(&u64, &mut Window, &mut App) + 'static,
) -> Div {
    if manager.items().is_empty() {
        return div();
    }
    let cb = std::rc::Rc::new(on_dismiss);
    let now = std::time::Instant::now();
    let mut layer = div().absolute().inset_0();

    for pos in InfoBarPosition::ALL {
        let matching: Vec<&InfoBarEntry> = manager
            .items()
            .iter()
            .filter(|e| e.position.unwrap_or(default_position) == pos)
            .collect();
        if matching.is_empty() {
            continue;
        }
        let mut stack = div()
            .absolute()
            .w(px(360.0))
            .max_w_full()
            .flex()
            .flex_col()
            .gap(px(8.0));
        stack = match pos {
            InfoBarPosition::Top => stack
                .top(px(12.0))
                .left(px(12.0))
                .right(px(12.0))
                .w_auto()
                .items_center(),
            InfoBarPosition::Bottom => stack
                .bottom(px(12.0))
                .left(px(12.0))
                .right(px(12.0))
                .w_auto()
                .items_center(),
            InfoBarPosition::TopLeft => stack.top(px(12.0)).left(px(12.0)),
            InfoBarPosition::TopRight => stack.top(px(12.0)).right(px(12.0)),
            InfoBarPosition::BottomLeft => stack.bottom(px(12.0)).left(px(12.0)),
            InfoBarPosition::BottomRight => stack.bottom(px(12.0)).right(px(12.0)),
        };

        for entry in matching {
            let id = entry.id;
            let cb_c = std::rc::Rc::clone(&cb);
            let mut toast = info_bar_toast_card(
                t,
                id,
                entry.severity,
                entry.title.clone(),
                entry.content.clone(),
                entry.duration_ms,
                entry.remaining_fraction(now),
                entry.show_progress,
                Some(Box::new(move |_, win, cx| cb_c(&id, win, cx))),
            );
            if matches!(pos, InfoBarPosition::Top | InfoBarPosition::Bottom) {
                toast = toast.max_w(px(440.0));
            }
            let anim_id = SharedString::from(format!("infobar-toast-{id}"));
            let animated = match pos {
                InfoBarPosition::TopLeft | InfoBarPosition::BottomLeft => {
                    fluent_slide_in_x(t.motion, anim_id, -18.0, 180.0, toast)
                }
                InfoBarPosition::Top => {
                    fluent_slide_in_y(t.motion, anim_id, -14.0, 180.0, toast)
                }
                InfoBarPosition::Bottom => {
                    fluent_slide_in_y(t.motion, anim_id, 14.0, 180.0, toast)
                }
                InfoBarPosition::TopRight | InfoBarPosition::BottomRight => {
                    fluent_slide_in_x(t.motion, anim_id, 18.0, 180.0, toast)
                }
            };
            stack = stack.child(animated);
        }
        layer = layer.child(stack);
    }

    layer
}
