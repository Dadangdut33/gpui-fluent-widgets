use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_row, param_switch,
    variant_section,
};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_time_picker_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"// 1. Popup TimePicker (matches DatePicker / CalendarPicker)
popover_anchor(
    &self.popups.anchors,
    "time-picker",
    time_picker_trigger(t, "tp-trig", {}, {}, {}, on_toggle),
);

// Inside floating popup:
time_picker_panel(t, "tp-panel", draft_hour, draft_minute, {}, on_draft, on_apply, on_cancel);

// 2. Inline TimePicker row
time_picker_row(t, "tp-inline", {}, {}, {}, on_change);"#,
        app.hour, app.minute, app.use_am_pm, app.use_am_pm, app.hour, app.minute, app.use_am_pm
    );

    let typical_code = r#"// Open a wheel-column TimePicker popup on trigger click:
popover_anchor(
    &self.popups.anchors,
    "time-picker",
    time_picker_trigger(t, "tp", self.hour, self.minute, self.use_am_pm, cx.listener(|this, _, win, cx| {
        this.draft_hour = this.hour;
        this.draft_minute = this.minute;
        this.toggle_time_picker_popup(win, cx);
    })),
);"#;

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(variant_section(
            t,
            "Popup TimePicker",
            "Click to open scrollable Hour / Minute / AM-PM wheel columns with Apply & Cancel",
            div().w(px(220.0)).child(popover_anchor(
                &app.popups.anchors,
                ActivePopover::TimePickerPanel.anchor_key(),
                time_picker_trigger(
                    t,
                    "demo-tp-popup-trig",
                    app.hour,
                    app.minute,
                    app.use_am_pm,
                    cx.listener(|this, _, win, cx| {
                        this.draft_hour = this.hour;
                        this.draft_minute = this.minute;
                        this.toggle_popover(ActivePopover::TimePickerPanel, win, cx);
                    }),
                ),
            )),
        ))
        .child(variant_section(
            t,
            "Inline TimePicker",
            "Direct stepper buttons and mouse-wheel columns",
            time_picker_row(
                t,
                "demo-tp",
                app.hour,
                app.minute,
                app.use_am_pm,
                cx.listener(|this, (h, m): &(u32, u32), _, cx| {
                    this.hour = *h;
                    this.minute = *m;
                    cx.notify();
                }),
            ),
        ));

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "12h AM/PM",
            param_switch(
                t,
                "tp-ampm",
                app.use_am_pm,
                cx.listener(|this, _, _, cx| {
                    this.use_am_pm = !this.use_am_pm;
                    cx.notify();
                }),
            ),
        ))
        .into_any_element();

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "DATE & TIME",
            "TimePicker",
            "Popup wheel-column TimePicker (matching DatePicker & CalendarPicker) plus inline 12-hour AM/PM and 24-hour selectors.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "dt-time-picker",
                title: "time_picker_trigger + time_picker_panel + time_picker_row",
                qt_equiv: "TimePicker / AMTimePicker",
                summary: "Choose times either via a compact trigger + floating wheel popup or an inline hour/minute row.",
                props: &[
                    PropDoc::new("hour / minute", "u32", "14:30", "24-hour clock hour (`0..24`) and minute (`0..60`)."),
                    PropDoc::new("use_am_pm", "bool", "false", "Switches both popup and inline pickers between 12-hour AM/PM and 24-hour formats."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_popup", t.bg_popup, "Wheel popup surface"),
                    StyleTokenDoc::color("t.accent", t.accent, "Active wheel value highlight"),
                ],
                style_notes: &["Every wheel column inside `time_picker_panel` supports clicking neighboring rows, chevrons, and smooth mouse-wheel scrolling."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
