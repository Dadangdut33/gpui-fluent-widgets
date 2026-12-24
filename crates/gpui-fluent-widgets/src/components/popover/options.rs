use super::anchor::PopoverPlacement;
use crate::common::anim::FluentMotion;
use gpui::*;

/// Configuration for opening a popup window (`WindowKind::PopUp`).
#[derive(Debug, Clone, Copy)]
pub struct PopupWindowOptions {
    pub placement: PopoverPlacement,
    pub gap_px: f32,
    pub size: Size<Pixels>,
    /// Whether the popup window should take keyboard focus when opened.
    /// Set to `false` for non-stealing autocomplete dropdowns while typing in the parent window.
    pub focus: bool,
    /// Whether the popup should automatically dismiss when it loses window activation.
    pub dismiss_on_blur: bool,
    /// When `true`, the popup dynamically repositions to stay anchored as the parent window moves
    /// or resizes instead of closing. Disabled (`false`) by default to avoid continuous reposition
    /// overhead when not needed.
    pub follow_window: bool,
    /// Automatically resize the popup window to tightly hug its rendered content so the native
    /// shadow aligns pixel-for-pixel with the popup surface.
    pub auto_size: bool,
    /// When `auto_size` is enabled, also shrink/expand the window width to the content's natural
    /// width instead of keeping `size.width`.
    pub fit_content_width: bool,
    /// Upper clamp for auto-resized popup dimensions.
    pub max_size: Size<Pixels>,
    /// Optional opaque surface background painted behind the popup root so zero sub-pixel edges
    /// bleed through at fractional DPI scales.
    pub surface_bg: Option<Rgba>,
    /// Renders the popup with a fully alpha-transparent window backdrop and disables the
    /// rectangular OS DWM shadow/frame on Windows. Ideal for non-rectangular callouts with
    /// protruding tails (like `TeachingTip`).
    pub transparent: bool,
    /// Transparent margin added around `transparent: true` popups so GPUI's own drop shadow
    /// renders unclipped inside the transparent window while screen placement compensates for it.
    pub transparent_padding_px: f32,
    /// Motion settings used for the popup's entrance animation.
    pub motion: FluentMotion,
}

impl Default for PopupWindowOptions {
    fn default() -> Self {
        Self {
            placement: PopoverPlacement::BottomStart,
            gap_px: 4.0,
            size: size(px(240.0), px(220.0)),
            focus: true,
            dismiss_on_blur: true,
            follow_window: false,
            auto_size: true,
            fit_content_width: false,
            max_size: size(px(920.0), px(640.0)),
            surface_bg: None,
            transparent: false,
            transparent_padding_px: 12.0,
            motion: FluentMotion::default(),
        }
    }
}

/// Computes screen-space popup window bounds anchored to `trigger_in_parent`, clamped and
/// auto-flipped to stay inside the active display.
pub fn compute_popup_screen_bounds(
    parent_window: &Window,
    trigger_in_parent: Bounds<Pixels>,
    placement: PopoverPlacement,
    gap_px: f32,
    popup_size: Size<Pixels>,
    cx: &App,
) -> Bounds<Pixels> {
    let parent_origin = parent_window.bounds().origin;
    let tx = f32::from(parent_origin.x + trigger_in_parent.origin.x);
    let ty = f32::from(parent_origin.y + trigger_in_parent.origin.y);
    let tw = f32::from(trigger_in_parent.size.width);
    let th = f32::from(trigger_in_parent.size.height);
    let pw = f32::from(popup_size.width).max(40.0);
    let ph = f32::from(popup_size.height).max(32.0);

    let mut x = match placement {
        PopoverPlacement::BottomStart | PopoverPlacement::TopStart => tx,
        PopoverPlacement::Bottom | PopoverPlacement::Top => tx + (tw - pw) * 0.5,
        PopoverPlacement::BottomEnd | PopoverPlacement::TopEnd => tx + tw - pw,
        PopoverPlacement::RightStart | PopoverPlacement::Right | PopoverPlacement::RightEnd => {
            tx + tw + gap_px
        }
        PopoverPlacement::LeftStart | PopoverPlacement::Left | PopoverPlacement::LeftEnd => {
            tx - pw - gap_px
        }
    };
    let mut y = match placement {
        PopoverPlacement::BottomStart | PopoverPlacement::Bottom | PopoverPlacement::BottomEnd => {
            ty + th + gap_px
        }
        PopoverPlacement::TopStart | PopoverPlacement::Top | PopoverPlacement::TopEnd => {
            ty - ph - gap_px
        }
        PopoverPlacement::RightStart | PopoverPlacement::LeftStart => ty,
        PopoverPlacement::Right | PopoverPlacement::Left => ty + (th - ph) * 0.5,
        PopoverPlacement::RightEnd | PopoverPlacement::LeftEnd => ty + th - ph,
    };

    if let Some(display) = parent_window.display(cx) {
        let db = display.bounds();
        let dx0 = f32::from(db.origin.x);
        let dy0 = f32::from(db.origin.y);
        let dx1 = dx0 + f32::from(db.size.width);
        let dy1 = dy0 + f32::from(db.size.height);

        if matches!(
            placement,
            PopoverPlacement::BottomStart | PopoverPlacement::Bottom | PopoverPlacement::BottomEnd
        ) && y + ph > dy1 - 8.0
            && ty - ph - gap_px >= dy0 + 8.0
        {
            y = ty - ph - gap_px;
        } else if matches!(
            placement,
            PopoverPlacement::TopStart | PopoverPlacement::Top | PopoverPlacement::TopEnd
        ) && y < dy0 + 8.0
            && ty + th + gap_px + ph <= dy1 - 8.0
        {
            y = ty + th + gap_px;
        }

        if matches!(
            placement,
            PopoverPlacement::RightStart | PopoverPlacement::Right | PopoverPlacement::RightEnd
        ) && x + pw > dx1 - 8.0
            && tx - pw - gap_px >= dx0 + 8.0
        {
            x = tx - pw - gap_px;
        } else if matches!(
            placement,
            PopoverPlacement::LeftStart | PopoverPlacement::Left | PopoverPlacement::LeftEnd
        ) && x < dx0 + 8.0
            && tx + tw + gap_px + pw <= dx1 - 8.0
        {
            x = tx + tw + gap_px;
        }

        x = x.clamp(dx0 + 4.0, (dx1 - pw - 4.0).max(dx0 + 4.0));
        y = y.clamp(dy0 + 4.0, (dy1 - ph - 4.0).max(dy0 + 4.0));
    }

    Bounds::new(point(px(x), px(y)), size(px(pw), px(ph)))
}
