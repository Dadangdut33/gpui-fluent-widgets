use super::DemoApp;
use chrono::{Datelike, NaiveDate};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

impl DemoApp {
    pub(super) fn render_round_menu_popup(
        &mut self,
        t: FluentTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let actions = vec![
            MenuAction::item("copy", "Copy")
                .with_icon("copy")
                .with_shortcut("Ctrl+C"),
            MenuAction::item("wrap", "Word wrap")
                .checkable(self.menu_wrap_checked, MenuIndicatorType::Check),
            MenuAction::item("compact", "Compact density").checkable(
                self.menu_radio_choice == "compact",
                MenuIndicatorType::Radio,
            ),
            MenuAction::item("roomy", "Roomy density")
                .checkable(self.menu_radio_choice == "roomy", MenuIndicatorType::Radio)
                .separator_after(),
            MenuAction::item("export", "Export")
                .with_icon("export")
                .with_children(vec![
                    MenuAction::item("exp-csv", "Export CSV").with_icon("file"),
                    MenuAction::item("exp-json", "Export JSON").with_icon("code"),
                ]),
        ];
        round_menu_with_submenus(
            t,
            "rm-pop",
            &actions,
            self.open_submenu_id.as_deref(),
            cx.listener(|this, id: &String, _, cx| match id.as_str() {
                "wrap" => {
                    this.menu_wrap_checked = !this.menu_wrap_checked;
                    cx.notify();
                }
                "compact" | "roomy" => {
                    this.menu_radio_choice = id.clone();
                    cx.notify();
                }
                "export" => {
                    this.open_submenu_id = if this.open_submenu_id.as_deref() == Some("export") {
                        None
                    } else {
                        Some("export".into())
                    };
                    cx.notify();
                }
                other => {
                    let chosen = other.to_string();
                    this.close_popovers(cx);
                    this.push_toast(
                        InfoBarSeverity::Info,
                        "RoundMenu",
                        format!("Triggered: {chosen}"),
                        cx,
                    );
                }
            }),
        )
        .into_any_element()
    }

    pub(super) fn render_flyout_popup(
        &mut self,
        t: FluentTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        flyout_view_closable(
            t,
            Some("info"),
            "Contextual Flyout",
            "Compact action card without a tail — ideal for quick confirmations or contextual details.",
            Some(
                push_button(
                    t,
                    "fl-ok-btn",
                    "Confirm",
                    ButtonVariant::Primary,
                    cx.listener(|this, _, _, cx| {
                        this.close_popovers(cx);
                        cx.notify();
                    }),
                )
                .into_any_element(),
            ),
            Some(Box::new(cx.listener(|this, _, _, cx| {
                this.close_popovers(cx);
                cx.notify();
            }))),
        )
        .into_any_element()
    }

    pub(super) fn render_teaching_tip_popup(
        &mut self,
        t: FluentTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tips = [
            (
                "TIP · 1 OF 3",
                "Feature Walkthrough",
                "TeachingTip stands apart from Flyout with its accent hero banner, directional beak tail, and step-by-step action footer.",
                "Next tip",
            ),
            (
                "TIP · 2 OF 3",
                "Contextual Guidance",
                "Use TeachingTip to onboard users to newly added features, keyboard shortcuts, or multi-step tours.",
                "Next tip",
            ),
            (
                "TIP · 3 OF 3",
                "All Set!",
                "You can point the beak tail Top, Bottom, Left, or Right to anchor clearly to any control.",
                "Finish tour",
            ),
        ];
        let idx = self.tip_step % tips.len();
        let (step_lbl, title, body, cta) = tips[idx];
        teaching_tip_view_rich(
            t,
            Some("sparkles"),
            Some(step_lbl.into()),
            title,
            body,
            self.tip_tail,
            Some((
                cta.into(),
                Box::new(cx.listener(move |this, _, _, cx| {
                    if idx + 1 >= 3 {
                        this.tip_step = 0;
                        this.close_popovers(cx);
                    } else {
                        this.tip_step = idx + 1;
                    }
                    cx.notify();
                })),
            )),
            Some(Box::new(cx.listener(|this, _, _, cx| {
                this.close_popovers(cx);
                cx.notify();
            }))),
        )
        .into_any_element()
    }

    pub(super) fn render_cmd_overflow_popup(
        &mut self,
        t: FluentTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        round_menu(
            t,
            "cmd-ov",
            &[
                MenuAction::item("dup", "Duplicate").with_icon("copy"),
                MenuAction::item("export", "Export").with_icon("export"),
                MenuAction::item("del", "Delete").with_icon("trash"),
            ],
            cx.listener(|this, id: &String, _, cx| {
                let chosen = id.clone();
                this.close_popovers(cx);
                this.push_toast(
                    InfoBarSeverity::Info,
                    "CommandBar Overflow",
                    format!("Selected: {chosen}"),
                    cx,
                );
            }),
        )
        .into_any_element()
    }

    pub(super) fn render_spin_presets_popup(
        &mut self,
        t: FluentTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        spin_flyout_view(
            t,
            "sb-pre",
            &[0, 10, 25, 50, 100],
            cx.listener(|this, v: &i64, _, cx| {
                this.spin_val = *v;
                this.double_val = *v as f64;
                let fv = *v as f64;
                this.spin_box_entity.update(cx, |s, cx| s.set_value(fv, cx));
                this.spin_int_entity.update(cx, |s, cx| s.set_value(fv, cx));
                this.close_popovers(cx);
                cx.notify();
            }),
        )
        .into_any_element()
    }

    pub(super) fn render_calendar_popup(
        &mut self,
        t: FluentTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        calendar_drilldown_view(
            t,
            "cal-pop",
            self.cal_mode,
            self.cal_year,
            self.cal_month,
            self.cal_date,
            cx.listener(|this, mode: &CalendarViewMode, _, cx| {
                this.cal_mode = *mode;
                cx.notify();
            }),
            cx.listener(|this, date: &NaiveDate, _, cx| {
                this.cal_date = *date;
                this.cal_year = date.year();
                this.cal_month = date.month();
                this.close_popovers(cx);
                cx.notify();
            }),
            cx.listener(|this, delta_months: &i32, _, cx| {
                let total = this.cal_year * 12 + (this.cal_month as i32 - 1) + *delta_months;
                this.cal_year = total.div_euclid(12);
                this.cal_month = (total.rem_euclid(12) + 1) as u32;
                cx.notify();
            }),
        )
        .into_any_element()
    }

    pub(super) fn render_picker_panel_popup(
        &mut self,
        t: FluentTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let years: Vec<String> = (2020..=2030).map(|y| y.to_string()).collect();
        let months: Vec<String> = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
        let y = 2020 + self.draft_year_idx as i32;
        let m = (self.draft_month_idx + 1) as u32;
        let max_d = days_in_month(y, m);
        let days: Vec<String> = (1..=max_d).map(|d| format!("{d:02}")).collect();
        let day_idx = self.draft_day_idx.min(days.len().saturating_sub(1));
        picker_panel(
            t,
            vec![
                cycle_list_widget(
                    t,
                    "dp-y",
                    &years,
                    self.draft_year_idx,
                    cx.listener(|this, i: &usize, _, cx| {
                        this.draft_year_idx = *i;
                        cx.notify();
                    }),
                )
                .into_any_element(),
                cycle_list_widget(
                    t,
                    "dp-m",
                    &months,
                    self.draft_month_idx,
                    cx.listener(|this, i: &usize, _, cx| {
                        this.draft_month_idx = *i;
                        cx.notify();
                    }),
                )
                .into_any_element(),
                cycle_list_widget(
                    t,
                    "dp-d",
                    &days,
                    day_idx,
                    cx.listener(|this, i: &usize, _, cx| {
                        this.draft_day_idx = *i;
                        cx.notify();
                    }),
                )
                .into_any_element(),
            ],
            cx.listener(move |this, _, _, cx| {
                let yr = 2020 + this.draft_year_idx as i32;
                let mo = (this.draft_month_idx + 1) as u32;
                let dy = ((this.draft_day_idx + 1) as u32).min(days_in_month(yr, mo));
                if let Some(d) = NaiveDate::from_ymd_opt(yr, mo, dy) {
                    this.cal_date = d;
                    this.cal_year = yr;
                    this.cal_month = mo;
                }
                this.close_popovers(cx);
                cx.notify();
            }),
            cx.listener(|this, _, _, cx| {
                this.close_popovers(cx);
                cx.notify();
            }),
        )
        .into_any_element()
    }

    pub(super) fn render_time_picker_popup(
        &mut self,
        t: FluentTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        time_picker_panel(
            t,
            "tp-pop",
            self.draft_hour,
            self.draft_minute,
            self.use_am_pm,
            cx.listener(|this, (h, m): &(u32, u32), _, cx| {
                this.draft_hour = *h;
                this.draft_minute = *m;
                cx.notify();
            }),
            cx.listener(|this, _, _, cx| {
                this.hour = this.draft_hour;
                this.minute = this.draft_minute;
                this.close_popovers(cx);
                cx.notify();
            }),
            cx.listener(|this, _, _, cx| {
                this.close_popovers(cx);
                cx.notify();
            }),
        )
        .into_any_element()
    }

    pub(super) fn render_color_dialog_popup(
        &mut self,
        t: FluentTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        color_dialog_with_alpha(
            t,
            self.picker_color,
            Some(self.hex_input.clone().into_any_element()),
            cx.listener(|this, col: &Rgba, _, cx| {
                this.picker_color = *col;
                let hx = format_hex(*col, false);
                this.hex_input.update(cx, |i, cx| i.set_value(hx, cx));
                cx.notify();
            }),
        )
        .into_any_element()
    }

    pub(super) fn render_color_palette_popup(
        &mut self,
        t: FluentTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal: Vec<Rgba> = FluentThemeColor::ALL.iter().map(|c| c.color()).collect();
        color_palette_popover(
            t,
            "cp-pop",
            &pal,
            self.picker_color,
            cx.listener(|this, col: &Rgba, _, cx| {
                this.picker_color = *col;
                let hx = format_hex(*col, false);
                this.hex_input.update(cx, |i, cx| i.set_value(hx, cx));
                this.close_popovers(cx);
                cx.notify();
            }),
        )
        .into_any_element()
    }

    pub(super) fn render_volume_popup(
        &mut self,
        t: FluentTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        volume_view(
            t,
            "vol-pop",
            self.volume,
            self.muted,
            cx.listener(|this, _, _, cx| {
                this.muted = !this.muted;
                cx.notify();
            }),
            cx.listener(|this, v: &f32, _, cx| {
                this.volume = *v;
                if *v > 0.01 {
                    this.muted = false;
                }
                cx.notify();
            }),
        )
        .into_any_element()
    }

    pub(super) fn render_fluent_popover_popup(
        &mut self,
        t: FluentTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        fluent_popover_surface(
            t,
            &self.popover_cfg,
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(t.text_secondary)
                        .child("Rich arbitrary content inside a tightly auto-sized floating popup window."),
                )
                .child(switch_button(
                    t,
                    "mp-sw",
                    self.popover_toggle,
                    "Live filter enabled",
                    "Live filter paused",
                    IndicatorPosition::Left,
                    cx.listener(|this, _, _, cx| {
                        this.popover_toggle = !this.popover_toggle;
                        cx.notify();
                    }),
                ))
                .child(push_button(
                    t,
                    "mp-done",
                    "Apply & Close",
                    ButtonVariant::Primary,
                    cx.listener(|this, _, _, cx| {
                        this.close_popovers(cx);
                        cx.notify();
                    }),
                )),
        )
        .into_any_element()
    }
}
