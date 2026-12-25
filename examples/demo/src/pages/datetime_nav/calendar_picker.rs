use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_segment,
};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_calendar_picker_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"popover_anchor(
    &self.popups.anchors,
    "calendar",
    calendar_picker_trigger_formatted(t, "cal", self.date, DateFormat::{:?}, on_toggle),
);

// Inside floating popup:
calendar_drilldown_view(t, "cal-view", self.mode, self.year, self.month, self.date, on_mode, on_select, on_delta)"#,
        app.date_fmt
    );

    let typical_code = r#"// Wire calendar drilldown callbacks inside your popup render closure:
calendar_drilldown_view(
    t, "cal-pop", self.cal_mode, self.cal_year, self.cal_month, self.cal_date,
    cx.listener(|this, mode: &CalendarViewMode, _, cx| { this.cal_mode = *mode; cx.notify(); }),
    cx.listener(|this, date: &NaiveDate, _, cx| {
        this.cal_date = *date;
        this.popups.close(cx);
        cx.notify();
    }),
    cx.listener(|this, delta_m: &i32, _, cx| {
        let total = this.cal_year * 12 + (this.cal_month as i32 - 1) + *delta_m;
        this.cal_year = total.div_euclid(12);
        this.cal_month = (total.rem_euclid(12) + 1) as u32;
        cx.notify();
    }),
)"#;

    let preview = div().w(px(260.0)).child(popover_anchor(
        &app.popups.anchors,
        ActivePopover::Calendar.anchor_key(),
        calendar_picker_trigger_formatted(
            t,
            "demo-cal-trig",
            app.cal_date,
            app.date_fmt,
            cx.listener(|this, _, win, cx| {
                this.toggle_popover(ActivePopover::Calendar, win, cx);
            }),
        ),
    ));

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "date_format",
            Some(format!("{:?}", app.date_fmt).into()),
            param_segment(
                t,
                "cal-fmt",
                &[
                    ("ymd", "YYYY-MM-DD"),
                    ("mdy", "MM/DD/YYYY"),
                    ("dmy", "DD/MM/YYYY"),
                ],
                match app.date_fmt {
                    DateFormat::Mdy => "mdy",
                    DateFormat::Dmy => "dmy",
                    _ => "ymd",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.date_fmt = match v.as_str() {
                        "mdy" => DateFormat::Mdy,
                        "dmy" => DateFormat::Dmy,
                        _ => DateFormat::Ymd,
                    };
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
            "CalendarPicker",
            "Interactive Day / Month / Year drill-down calendar inside an auto-sized floating popup.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "dt-calendar",
                title: "calendar_picker_trigger_formatted + calendar_drilldown_view",
                qt_equiv: "CalendarPicker / FastCalendarPicker",
                summary: "Click the header to zoom out from Day -> Month -> Year views, or jump straight to Today.",
                props: &[
                    PropDoc::new("mode", "CalendarViewMode", "Day", "Day, Month, or Year view."),
                    PropDoc::new("date_format", "DateFormat", "Ymd", "Ymd, Mdy, Dmy, or ZhYmd formatting."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_popup", t.bg_popup, "Calendar card surface"),
                    StyleTokenDoc::color("t.accent", t.accent, "Selected date pill"),
                ],
                style_notes: &["Today's date is outlined automatically and selectable via the footer `Today` shortcut."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
