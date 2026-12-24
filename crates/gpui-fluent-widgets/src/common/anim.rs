use gpui::*;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

/// Global frame-rate cap policy for smooth scrolling & driven animations.
///
/// Defaults to [`MaxFps::FollowMonitor`], matching the active display's native refresh rate
/// (e.g. 60 Hz, 120 Hz, 144 Hz, 165 Hz, 240 Hz, 360 Hz) instead of locking to a fixed cap.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum MaxFps {
    /// Automatically follow the active display's refresh rate (default).
    #[default]
    FollowMonitor,
    /// Cap driven animation/scroll steps to a custom frame rate (clamped to `15..=1000`).
    Custom(u32),
    /// Do not artificially cap frame pacing; step on every available frame.
    Uncapped,
}

impl MaxFps {
    pub fn label(self) -> String {
        match self {
            Self::FollowMonitor => format!("Follow Monitor ({} Hz)", detect_monitor_refresh_hz()),
            Self::Custom(fps) => format!("{fps} FPS"),
            Self::Uncapped => "Uncapped".into(),
        }
    }

    /// Resolves the target frame rate in Hz, returning `None` when [`Self::Uncapped`].
    pub fn resolved_hz(self) -> Option<u32> {
        match self {
            Self::FollowMonitor => Some(detect_monitor_refresh_hz()),
            Self::Custom(fps) => Some(fps.clamp(15, 1000)),
            Self::Uncapped => None,
        }
    }

    /// Returns the minimum frame interval when a manual custom lower cap is active, or `None`
    /// when following monitor vsync natively or running uncapped.
    pub fn custom_frame_interval(self) -> Option<Duration> {
        match self {
            Self::Custom(fps) => Some(Duration::from_secs_f64(1.0 / fps.clamp(15, 1000) as f64)),
            Self::FollowMonitor | Self::Uncapped => None,
        }
    }
}

/// Detects the primary display's vertical refresh rate in Hz (falls back to 60 Hz if unavailable).
pub fn detect_monitor_refresh_hz() -> u32 {
    #[cfg(target_os = "windows")]
    {
        const VREFRESH: i32 = 116;
        #[link(name = "user32")]
        unsafe extern "system" {
            fn GetDC(hwnd: isize) -> isize;
            fn ReleaseDC(hwnd: isize, hdc: isize) -> i32;
        }
        #[link(name = "gdi32")]
        unsafe extern "system" {
            fn GetDeviceCaps(hdc: isize, index: i32) -> i32;
        }
        unsafe {
            let hdc = GetDC(0);
            if hdc != 0 {
                let hz = GetDeviceCaps(hdc, VREFRESH);
                ReleaseDC(0, hdc);
                if (24..=1000).contains(&hz) {
                    return hz as u32;
                }
            }
        }
        60
    }
    #[cfg(not(target_os = "windows"))]
    {
        60
    }
}

/// Integrated motion settings embedded directly inside `FluentTheme`, just like colors.
///
/// Every widget receives `t: FluentTheme`, so `t.motion` gives every component
/// consistent Fluent durations, easing curves, spring physics, and frame-rate policy.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct FluentMotion {
    pub enabled: bool,
    pub preset: AnimationPreset,
    pub reduce_motion: bool,
    /// Global frame-rate pacing policy (defaults to [`MaxFps::FollowMonitor`]).
    #[serde(default)]
    pub max_fps: MaxFps,
}

impl Default for FluentMotion {
    fn default() -> Self {
        Self {
            enabled: true,
            preset: AnimationPreset::Standard,
            reduce_motion: false,
            max_fps: MaxFps::FollowMonitor,
        }
    }
}

impl FluentMotion {
    pub const fn off() -> Self {
        Self {
            enabled: false,
            preset: AnimationPreset::Off,
            reduce_motion: true,
            max_fps: MaxFps::FollowMonitor,
        }
    }

    pub const fn snappy() -> Self {
        Self {
            enabled: true,
            preset: AnimationPreset::Snappy,
            reduce_motion: false,
            max_fps: MaxFps::FollowMonitor,
        }
    }

    pub const fn standard() -> Self {
        Self {
            enabled: true,
            preset: AnimationPreset::Standard,
            reduce_motion: false,
            max_fps: MaxFps::FollowMonitor,
        }
    }

    pub const fn smooth() -> Self {
        Self {
            enabled: true,
            preset: AnimationPreset::Smooth,
            reduce_motion: false,
            max_fps: MaxFps::FollowMonitor,
        }
    }

    pub const fn from_preset(preset: AnimationPreset) -> Self {
        match preset {
            AnimationPreset::Off => Self::off(),
            AnimationPreset::Snappy => Self::snappy(),
            AnimationPreset::Standard => Self::standard(),
            AnimationPreset::Smooth => Self::smooth(),
        }
    }

    pub const fn with_max_fps(mut self, max_fps: MaxFps) -> Self {
        self.max_fps = max_fps;
        self
    }

    pub fn from_config(cfg: &AnimationConfig) -> Self {
        Self {
            enabled: cfg.enabled,
            preset: cfg.preset,
            reduce_motion: cfg.reduce_motion,
            max_fps: MaxFps::FollowMonitor,
        }
    }

    pub fn is_enabled(self) -> bool {
        self.enabled && !self.reduce_motion && self.preset != AnimationPreset::Off
    }

    pub fn duration_ms(self, base_ms: f32) -> f32 {
        if !self.is_enabled() {
            0.0
        } else {
            (base_ms * self.preset.speed_multiplier()).max(1.0)
        }
    }

    pub fn duration(self, base_ms: f32) -> Duration {
        let ms = self.duration_ms(base_ms);
        if ms <= 0.0 {
            Duration::from_millis(1)
        } else {
            Duration::from_secs_f32(ms / 1000.0)
        }
    }

    /// Creates a one-shot GPUI `Animation` using Fluent easing and the active speed preset.
    pub fn animation(self, base_ms: f32, curve: FluentAnimationType) -> Animation {
        if !self.is_enabled() {
            return Animation::new(Duration::from_millis(1)).with_easing(|_| 1.0);
        }
        Animation::new(self.duration(base_ms)).with_easing(move |t| curve.ease(t))
    }

    /// Creates a repeating GPUI `Animation` (e.g. for indeterminate progress indicators).
    pub fn repeat_animation(self, base_ms: f32, curve: FluentAnimationType) -> Animation {
        let dur = if self.preset == AnimationPreset::Off {
            Duration::from_secs_f32((base_ms / 1000.0).max(0.2))
        } else {
            Duration::from_secs_f32(((base_ms * self.preset.speed_multiplier()) / 1000.0).max(0.2))
        };
        Animation::new(dur)
            .repeat()
            .with_easing(move |t| curve.ease(t))
    }

    /// Spring physics tuned for Fluent controls (switches, indicators, rails, progress fills).
    pub fn spring_config(self) -> SpringConfig {
        match self.preset {
            AnimationPreset::Off => SpringConfig::new(1000.0, 100.0, 1.0),
            AnimationPreset::Snappy => SpringConfig::new(520.0, 36.0, 1.0),
            AnimationPreset::Standard => SpringConfig::new(340.0, 29.0, 1.0),
            AnimationPreset::Smooth => SpringConfig::new(210.0, 24.0, 1.0),
        }
    }

    /// Builds a GPUI `SpringAnimation<f32>` that snaps immediately when animations are disabled.
    pub fn spring(self, target: f32) -> SpringAnimation<f32> {
        let anim = SpringAnimation::new(self.spring_config()).to(target);
        if self.is_enabled() {
            anim
        } else {
            anim.playback(SpringPlayback::Completed)
        }
    }
}

/// Applies an integrated Fluent fade-in animation to a `Div`.
pub fn fluent_fade_in(
    motion: FluentMotion,
    id: impl Into<ElementId>,
    base_ms: f32,
    el: Div,
) -> AnyElement {
    if !motion.is_enabled() {
        return el.into_any_element();
    }
    el.with_animation(
        id,
        motion.animation(base_ms, FluentAnimationType::FastInvoke),
        |d, p| d.opacity(p),
    )
    .into_any_element()
}

/// Applies an integrated Fluent vertical slide + fade entrance animation to a `Div`.
pub fn fluent_slide_in_y(
    motion: FluentMotion,
    id: impl Into<ElementId>,
    offset_px: f32,
    base_ms: f32,
    el: Div,
) -> AnyElement {
    if !motion.is_enabled() {
        return el.into_any_element();
    }
    el.with_animation(
        id,
        motion.animation(base_ms, FluentAnimationType::FastInvoke),
        move |d, p| {
            let dy = (1.0 - p) * offset_px;
            if dy >= 0.0 {
                d.opacity(0.25 + 0.75 * p).mt(px(dy))
            } else {
                d.opacity(0.25 + 0.75 * p).mb(px(-dy))
            }
        },
    )
    .into_any_element()
}

/// Applies an integrated Fluent horizontal slide + fade entrance animation to a `Div`.
pub fn fluent_slide_in_x(
    motion: FluentMotion,
    id: impl Into<ElementId>,
    offset_px: f32,
    base_ms: f32,
    el: Div,
) -> AnyElement {
    if !motion.is_enabled() {
        return el.into_any_element();
    }
    el.with_animation(
        id,
        motion.animation(base_ms, FluentAnimationType::FastInvoke),
        move |d, p| {
            let dx = (1.0 - p) * offset_px;
            if dx >= 0.0 {
                d.opacity(0.25 + 0.75 * p).ml(px(dx))
            } else {
                d.opacity(0.25 + 0.75 * p).mr(px(-dx))
            }
        },
    )
    .into_any_element()
}

/// Applies an integrated Fluent popup entrance (fade + slight vertical drop) to a `Div`.
pub fn fluent_pop_in(motion: FluentMotion, id: impl Into<ElementId>, el: Div) -> AnyElement {
    fluent_slide_in_y(motion, id, -6.0, 145.0, el)
}

/// Animation speed preset matching `FluentAnimationSpeed`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum FluentAnimationSpeed {
    Fast,
    #[default]
    Medium,
    Slow,
}

impl FluentAnimationSpeed {
    pub fn duration_ms(self) -> f32 {
        match self {
            Self::Fast => 120.0,
            Self::Medium => 190.0,
            Self::Slow => 300.0,
        }
    }
}

/// Animation curve family matching `FluentAnimationType`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum FluentAnimationType {
    #[default]
    FastInvoke,
    StrongInvoke,
    FastDismiss,
    SoftDismiss,
    PointToPoint,
    FadeInOut,
}

impl FluentAnimationType {
    pub fn ease(self, raw_t: f32) -> f32 {
        let t = raw_t.clamp(0.0, 1.0);
        match self {
            Self::FastInvoke => 1.0 - (1.0 - t).powi(3),
            Self::StrongInvoke => 1.0 - (1.0 - t).powi(5),
            Self::FastDismiss => t * t * t,
            Self::SoftDismiss => t * t,
            Self::PointToPoint => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
            Self::FadeInOut => t * t * (3.0 - 2.0 * t),
        }
    }
}

/// User-facing animation speed preset.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum AnimationPreset {
    Off,
    Snappy,
    #[default]
    Standard,
    Smooth,
}

impl AnimationPreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Snappy => "Snappy",
            Self::Standard => "Standard",
            Self::Smooth => "Smooth",
        }
    }

    pub fn speed_multiplier(self) -> f32 {
        match self {
            Self::Off => 0.0,
            Self::Snappy => 0.65,
            Self::Standard => 1.0,
            Self::Smooth => 1.45,
        }
    }
}

/// Animation preference configuration driving `UiAnimator`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AnimationConfig {
    pub enabled: bool,
    pub preset: AnimationPreset,
    pub page_transitions: bool,
    pub nav_indicator_slide: bool,
    pub sidebar_motion: bool,
    pub popup_motion: bool,
    pub reduce_motion: bool,
}

impl Default for AnimationConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            preset: AnimationPreset::Standard,
            page_transitions: true,
            nav_indicator_slide: true,
            sidebar_motion: true,
            popup_motion: true,
            reduce_motion: false,
        }
    }
}

impl AnimationConfig {
    pub fn duration_ms(&self, base_ms: f32) -> f32 {
        if !self.enabled || self.reduce_motion {
            0.0
        } else {
            base_ms * self.preset.speed_multiplier()
        }
    }
}

/// Smooth scalar tween for frame-accurate GPUI transitions.
#[derive(Debug, Clone, Copy)]
pub struct Tween {
    from: f32,
    to: f32,
    started: Instant,
    duration_ms: f32,
    curve: FluentAnimationType,
}

impl Tween {
    pub fn settled(val: f32) -> Self {
        Self {
            from: val,
            to: val,
            started: Instant::now(),
            duration_ms: 0.0,
            curve: FluentAnimationType::FastInvoke,
        }
    }

    pub fn with_curve(mut self, curve: FluentAnimationType) -> Self {
        self.curve = curve;
        self
    }

    pub fn animate_to(&mut self, target: f32, duration_ms: f32) {
        let cur = self.value();
        if (cur - target).abs() < 0.001 || duration_ms <= 0.0 {
            self.from = target;
            self.to = target;
            self.duration_ms = 0.0;
            self.started = Instant::now();
            return;
        }
        self.from = cur;
        self.to = target;
        self.duration_ms = duration_ms;
        self.started = Instant::now();
    }

    pub fn restart(&mut self, from: f32, to: f32, duration_ms: f32) {
        if duration_ms <= 0.0 {
            self.from = to;
            self.to = to;
            self.duration_ms = 0.0;
            self.started = Instant::now();
            return;
        }
        self.from = from;
        self.to = to;
        self.duration_ms = duration_ms;
        self.started = Instant::now();
    }

    pub fn target(&self) -> f32 {
        self.to
    }

    pub fn is_running(&self) -> bool {
        if self.duration_ms <= 0.0 || (self.from - self.to).abs() < 0.001 {
            return false;
        }
        (self.started.elapsed().as_secs_f32() * 1000.0) < self.duration_ms
    }

    pub fn value(&self) -> f32 {
        if self.duration_ms <= 0.0 || (self.from - self.to).abs() < 0.001 {
            return self.to;
        }
        let raw_t =
            ((self.started.elapsed().as_secs_f32() * 1000.0) / self.duration_ms).clamp(0.0, 1.0);
        let eased = self.curve.ease(raw_t);
        self.from + (self.to - self.from) * eased
    }
}

/// Central GPUI animation controller driving rail collapse/expand, sliding active indicators,
/// page transitions, and popup animations at display refresh rate (0% CPU at rest).
pub struct UiAnimator {
    pub live_drawer: Tween,
    pub main_rail_w: Tween,
    pub settings_sidebar_w: Tween,
    pub main_nav_y: Tween,
    pub page_enter: Tween,
    pub settings_enter: Tween,
    pub popup_enter: Tween,
    pub hub_position: Tween,
    pub tab_enter: Tween,
}

impl Default for UiAnimator {
    fn default() -> Self {
        Self {
            live_drawer: Tween::settled(0.0),
            main_rail_w: Tween::settled(48.0),
            settings_sidebar_w: Tween::settled(196.0),
            main_nav_y: Tween::settled(0.0),
            page_enter: Tween::settled(1.0),
            settings_enter: Tween::settled(1.0),
            popup_enter: Tween::settled(1.0),
            hub_position: Tween::settled(0.0),
            tab_enter: Tween::settled(1.0),
        }
    }
}

impl UiAnimator {
    pub fn any_running(&self) -> bool {
        self.live_drawer.is_running()
            || self.main_rail_w.is_running()
            || self.settings_sidebar_w.is_running()
            || self.main_nav_y.is_running()
            || self.page_enter.is_running()
            || self.settings_enter.is_running()
            || self.popup_enter.is_running()
            || self.hub_position.is_running()
            || self.tab_enter.is_running()
    }

    pub fn set_main_rail_collapsed(&mut self, collapsed: bool, cfg: &AnimationConfig) {
        let target = if collapsed { 48.0 } else { 210.0 };
        let dur = if cfg.sidebar_motion {
            cfg.duration_ms(190.0)
        } else {
            0.0
        };
        self.main_rail_w.animate_to(target, dur);
    }

    pub fn set_settings_sidebar_collapsed(&mut self, collapsed: bool, cfg: &AnimationConfig) {
        let target = if collapsed { 46.0 } else { 196.0 };
        let dur = if cfg.sidebar_motion {
            cfg.duration_ms(180.0)
        } else {
            0.0
        };
        if (self.settings_sidebar_w.target() - target).abs() > 0.5 {
            self.settings_sidebar_w.animate_to(target, dur);
        }
    }

    pub fn trigger_page_switch(&mut self, nav_slot_index: Option<usize>, cfg: &AnimationConfig) {
        if let Some(slot) = nav_slot_index {
            let target_y = slot as f32 * 36.0;
            let dur = if cfg.nav_indicator_slide {
                cfg.duration_ms(185.0)
            } else {
                0.0
            };
            self.main_nav_y.animate_to(target_y, dur);
        }
        let pdur = if cfg.page_transitions {
            cfg.duration_ms(170.0)
        } else {
            0.0
        };
        self.page_enter.restart(0.0, 1.0, pdur);
    }

    pub fn trigger_settings_switch(&mut self, cfg: &AnimationConfig) {
        let dur = if cfg.page_transitions {
            cfg.duration_ms(150.0)
        } else {
            0.0
        };
        self.settings_enter.restart(0.0, 1.0, dur);
    }

    pub fn trigger_popup_open(&mut self, cfg: &AnimationConfig) {
        let dur = if cfg.popup_motion {
            cfg.duration_ms(135.0)
        } else {
            0.0
        };
        self.popup_enter.restart(0.0, 1.0, dur);
    }

    pub fn trigger_tab_switch(&mut self, cfg: &AnimationConfig) {
        let dur = if cfg.nav_indicator_slide || cfg.page_transitions {
            cfg.duration_ms(190.0)
        } else {
            0.0
        };
        self.tab_enter.restart(0.0, 1.0, dur);
    }
}
