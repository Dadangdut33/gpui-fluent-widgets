use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, variant_section,
};
use crate::{ActivePopover, DemoApp};
use chrono::Datelike;
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_date_picker_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"popover_anchor(
    &self.popups.anchors,
    "date-picker",
    date_time_edit(t, "dp", DateFormat::{:?}.format(self.date), "calendar", false, on_toggle),
);

// Inside floating popup:
picker_panel(t, vec![year_col, month_col, day_col], on_apply, on_cancel)"#,
        app.date_fmt
    );

    let typical_code = r#"// Combine three cycle_list_widget columns inside picker_panel:
picker_panel(
    t,
    vec![
        cycle_list_widget(t, "y", &years, draft_year_idx, on_year).into_any_element(),
        cycle_list_widget(t, "m", &months, draft_month_idx, on_month).into_any_element(),
        cycle_list_widget(t, "d", &days, draft_day_idx, on_day).into_any_element(),
    ],
    on_apply,
    on_cancel,
)"#;

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(variant_section(
            t,
            "Popup DatePicker",
            "Scrollable 3-column wheel popup with Apply & Cancel",
            div().w(px(280.0)).child(popover_anchor(
                &app.popups.anchors,
                ActivePopover::PickerPanel.anchor_key(),
                date_time_edit(
                    t,
                    "demo-dp-trig",
                    app.date_fmt.format(app.cal_date),
                    "calendar",
                    false,
                    cx.listener(|this, _, win, cx| {
                        this.draft_year_idx = (this.cal_date.year() - 2020).clamp(0, 10) as usize;
                        this.draft_month_idx = this.cal_date.month().saturating_sub(1) as usize;
                        this.draft_day_idx = this.cal_date.day().saturating_sub(1) as usize;
                        this.toggle_popover(ActivePopover::PickerPanel, win, cx);
                    }),
                ),
            )),
        ))
        .child(variant_section(
            t,
            "Inline DatePicker Row",
            "Direct click or mouse-wheel stepping for Year, Month, and Day",
            date_picker_row(
                t,
                "demo-dp-inline",
                app.cal_date,
                cx.listener(|this, (dy, dm, dd): &(i32, i32, i32), _, cx| {
                    this.cal_date = shift_date(this.cal_date, *dy, *dm, *dd);
                    this.cal_year = this.cal_date.year();
                    this.cal_month = this.cal_date.month();
                    cx.notify();
                }),
            ),
        ));

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "DATE & TIME",
            "DatePicker",
            "Windows 11 three-column Year / Month / Day wheel popup picker and inline date stepper.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "dt-date-picker",
                title: "date_time_edit + picker_panel + date_picker_row",
                qt_equiv: "DatePicker / ZhDatePicker",
                summary: "Scrollable Year, Month, and Day columns with draft state that commits only on Apply.",
                props: &[
                    PropDoc::new("date", "NaiveDate", "Today", "Selected calendar date."),
                    PropDoc::new("cycle_list_widget", "wheel column", "—", "Scrollable wheel column supporting clicks and mouse wheel."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_popup", t.bg_popup, "Picker panel surface"),
                    StyleTokenDoc::color("t.accent", t.accent, "Active row selection highlight"),
                ],
                style_notes: &["Day column automatically clamps to the valid day count for the chosen year and month (including leap years)."],
                code,
                typical_code,
            },
            preview,
            None,
        ))
}
