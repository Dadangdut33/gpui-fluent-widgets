use super::DemoApp;
use crate::routes::ActivePopover;
use gpui::*;
use gpui_fluent_widgets::prelude::*;

impl DemoApp {
    // -----------------------------------------------------------------------
    // Popup Window Management (Auto-Sized + Optional Parent Window Follow)
    // -----------------------------------------------------------------------
    pub(crate) fn is_popover_open(&self, kind: ActivePopover) -> bool {
        self.popups.is_open(kind.anchor_key())
    }

    pub(crate) fn close_popovers(&mut self, cx: &mut Context<Self>) {
        self.open_submenu_id = None;
        self.popups.close(cx);
    }

    pub(crate) fn toggle_popover(
        &mut self,
        kind: ActivePopover,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = kind.anchor_key();
        if self.popups.is_open(key) {
            self.close_popovers(cx);
            cx.notify();
            return;
        }
        if self.popups.was_just_dismissed(key) {
            return;
        }
        self.open_popover(kind, window, cx);
    }

    pub(crate) fn open_popover(
        &mut self,
        kind: ActivePopover,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let t = self.theme();
        let key = kind.anchor_key();
        let trigger_w = self
            .popups
            .anchors
            .get(key)
            .map(|b| f32::from(b.size.width).max(200.0))
            .unwrap_or(260.0);
        let follow = self.popup_follow_window;

        let base = |w: f32, h: f32, fit_w: bool, focus: bool| PopupWindowOptions {
            placement: PopoverPlacement::BottomStart,
            gap_px: 4.0,
            size: size(px(w), px(h)),
            focus,
            dismiss_on_blur: focus,
            auto_size: true,
            fit_content_width: fit_w,
            follow_window: follow,
            max_size: size(px(880.0), px(580.0)),
            surface_bg: Some(t.bg_popup),
            transparent: false,
            transparent_padding_px: 12.0,
            motion: t.motion,
        };
        let resolve_w =
            |policy: &PopoverWidth| policy.resolve(&self.popups.anchors, key, trigger_w);

        let (opts, init_focus) = match kind {
            ActivePopover::RoundMenu | ActivePopover::SplitBtnMenu => {
                (base(200.0, 180.0, true, true), None)
            }
            ActivePopover::Flyout => (base(284.0, 120.0, true, true), None),
            ActivePopover::TeachingTip => {
                let mut o = base(356.0, 210.0, true, true);
                o.placement = self.tip_tail.recommended_placement();
                o.gap_px = 4.0;
                o.transparent = true;
                o.transparent_padding_px = 12.0;
                o.surface_bg = None;
                (o, None)
            }
            ActivePopover::CmdOverflow => (base(190.0, 110.0, true, true), None),
            ActivePopover::SpinPresets => (base(210.0, 44.0, true, true), None),
            ActivePopover::Calendar => (base(284.0, 310.0, true, true), None),
            ActivePopover::PickerPanel => (base(290.0, 260.0, true, true), None),
            ActivePopover::TimePickerPanel => (
                base(
                    if self.use_am_pm { 316.0 } else { 226.0 },
                    240.0,
                    true,
                    true,
                ),
                None,
            ),
            ActivePopover::ColorDialog => (base(286.0, 320.0, true, true), None),
            ActivePopover::ColorPalette => (base(250.0, 140.0, true, true), None),
            ActivePopover::Volume => (base(200.0, 48.0, true, true), None),
            ActivePopover::FluentPopover => {
                let (w, fit_w) = resolve_w(&self.popover_cfg.width);
                let mut o = base(w, 150.0, fit_w, true);
                o.placement = self.popover_cfg.placement;
                o.gap_px = self.popover_cfg.offset_px;
                o.follow_window = self.popover_cfg.follow_window || follow;
                (o, None)
            }
            ActivePopover::Autocomplete => {
                let (w, fit_w) = resolve_w(&self.ac_cfg.popover_width);
                (base(w, 210.0, fit_w, false), None)
            }
            ActivePopover::Cascader => (base(330.0, 220.0, true, true), None),
            ActivePopover::ComboboxPrimitive | ActivePopover::ComboboxRich => {
                let (w, fit_w) = resolve_w(&self.cb_popover_width);
                (base(w, 240.0, fit_w, true), None)
            }
            ActivePopover::ComboboxPopover => {
                let (w, fit_w) = resolve_w(&self.cb_popover_width);
                (
                    base(w, 260.0, fit_w, true),
                    Some(self.cb_popover_search.focus_handle(cx)),
                )
            }
            ActivePopover::MultiSelect => {
                let (w, fit_w) = resolve_w(&self.ms_cfg.popover_width);
                (base(w, 220.0, fit_w, false), None)
            }
            ActivePopover::Select => {
                let (w, fit_w) = resolve_w(&self.select_cfg.popover_width);
                (
                    base(w, 240.0, fit_w, true),
                    self.select_cfg
                        .searchable
                        .then(|| self.select_search.focus_handle(cx)),
                )
            }
            ActivePopover::TagsInput => {
                let (w, fit_w) = resolve_w(&self.tags_cfg.popover_width);
                (base(w, 210.0, fit_w, false), None)
            }
            ActivePopover::TreeSelect => {
                let (w, fit_w) = resolve_w(&self.ts_cfg.popover_width);
                (
                    base(w, 260.0, fit_w, true),
                    self.ts_cfg
                        .searchable
                        .then(|| self.tree_select_search.focus_handle(cx)),
                )
            }
        };

        let entity = cx.entity().clone();
        self.popups.open(
            key,
            window,
            entity,
            opts,
            init_focus,
            move |app, _win, cx| app.render_popup_content(kind, cx),
            move |app, cx| {
                app.open_submenu_id = None;
                app.popups.mark_closed(key);
                cx.notify();
            },
            cx,
        );
        cx.notify();
    }
}
