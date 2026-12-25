use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use chrono::{Datelike, NaiveDate};
use gpui::*;
use std::rc::Rc;

/// Returns the number of calendar days in `(year, month)` (accounting for leap years).
pub fn days_in_month(year: i32, month: u32) -> u32 {
    let m = month.clamp(1, 12);
    if m == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, m + 1, 1)
    }
    .and_then(|d| d.pred_opt())
    .map(|d| d.day())
    .unwrap_or(30)
}

/// Applies `(delta_year, delta_month, delta_day)` safely to a `NaiveDate`, clamping days to the
/// target month's true length (28/29/30/31) and wrapping months/days cleanly.
pub fn shift_date(date: NaiveDate, dy: i32, dm: i32, dd: i32) -> NaiveDate {
    let mut year = (date.year() + dy).clamp(1900, 2199);
    let mut month_zero = date.month() as i32 - 1 + dm;
    year = (year + month_zero.div_euclid(12)).clamp(1900, 2199);
    month_zero = month_zero.rem_euclid(12);
    let month = (month_zero + 1) as u32;
    let max_d = days_in_month(year, month) as i32;
    let raw_day = date.day() as i32 + dd;
    let day = if dd != 0 {
        ((raw_day - 1).rem_euclid(max_d) + 1) as u32
    } else {
        (date.day() as i32).clamp(1, max_d) as u32
    };
    NaiveDate::from_ymd_opt(year, month, day).unwrap_or(date)
}

/// Date string formatting style (`MM_DD_YYYY`, `YYYY_MM_DD`, `DD_MM_YYYY`, `ZhDatePicker`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DateFormat {
    #[default]
    Ymd,
    Mdy,
    Dmy,
    ZhYmd,
}

impl DateFormat {
    pub fn format(self, date: NaiveDate) -> String {
        match self {
            Self::Ymd => format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day()),
            Self::Mdy => format!("{:02}/{:02}/{:04}", date.month(), date.day(), date.year()),
            Self::Dmy => format!("{:02}/{:02}/{:04}", date.day(), date.month(), date.year()),
            Self::ZhYmd => format!("{}年{}月{}日", date.year(), date.month(), date.day()),
        }
    }
}

/// Compact calendar trigger button (`CalendarPicker` / `FastCalendarPicker`).
pub fn calendar_picker_trigger(
    t: FluentTheme,
    id: impl Into<ElementId>,
    date: NaiveDate,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    calendar_picker_trigger_formatted(t, id, date, DateFormat::Ymd, on_click)
}

/// Compact calendar trigger button formatting `date` with `date_format`.
pub fn calendar_picker_trigger_formatted(
    t: FluentTheme,
    id: impl Into<ElementId>,
    date: NaiveDate,
    date_format: DateFormat,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(30.0))
        .px(px(10.0))
        .min_w(px(164.0))
        .rounded(px(5.0))
        .bg(t.bg_control)
        .border_1()
        .border_color(t.border_control)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.0))
        .cursor_pointer()
        .hover(move |s| s.bg(t.bg_control_hover))
        .child(
            div()
                .text_xs()
                .text_color(t.text_primary)
                .child(date_format.format(date)),
        )
        .child(fluent_icon("calendar", 13.0, t.text_secondary))
        .on_click(on_click)
}

/// Three-column date selector (`DatePicker`).
pub fn date_picker_row(
    t: FluentTheme,
    id_prefix: &'static str,
    date: NaiveDate,
    on_delta: impl Fn(&(i32, i32, i32), &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_delta);
    let cell = |id_s: &str, label: &str, text: String, dy: i32, dm: i32, dd: i32| {
        let cb_u = Rc::clone(&cb);
        let cb_d = Rc::clone(&cb);
        let cb_w = Rc::clone(&cb);
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(3.0))
            .child(
                div()
                    .text_size(px(10.0))
                    .text_color(t.text_muted)
                    .child(label.to_string()),
            )
            .child(
                div()
                    .id(SharedString::from(format!("{id_prefix}-{id_s}-up")))
                    .w(px(46.0))
                    .h(px(20.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(t.bg_control_hover))
                    .child(fluent_icon("chevron-up", 11.0, t.text_secondary))
                    .on_click(move |_, win, cx| cb_u(&(dy, dm, dd), win, cx)),
            )
            .child(
                div()
                    .id(SharedString::from(format!("{id_prefix}-{id_s}-val")))
                    .min_w(px(50.0))
                    .h(px(30.0))
                    .px(px(8.0))
                    .rounded(px(5.0))
                    .bg(t.bg_input)
                    .border_1()
                    .border_color(t.border_control)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(t.text_primary)
                    .on_scroll(move |ev: &ScrollEvent, win, cx| {
                        cx.stop_propagation();
                        let dir = match ev.delta {
                            ScrollDelta::Lines(l) => l.y,
                            ScrollDelta::Pixels(p) => f32::from(p.y),
                        };
                        if dir > 0.0 {
                            cb_w(&(dy, dm, dd), win, cx);
                        } else if dir < 0.0 {
                            cb_w(&(-dy, -dm, -dd), win, cx);
                        }
                    })
                    .child(text),
            )
            .child(
                div()
                    .id(SharedString::from(format!("{id_prefix}-{id_s}-dn")))
                    .w(px(46.0))
                    .h(px(20.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(t.bg_control_hover))
                    .child(fluent_icon("chevron-down", 11.0, t.text_secondary))
                    .on_click(move |_, win, cx| cb_d(&(-dy, -dm, -dd), win, cx)),
            )
    };
    div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(cell("y", "Year", format!("{:04}", date.year()), 1, 0, 0))
        .child(
            div()
                .pt(px(14.0))
                .text_xs()
                .text_color(t.text_muted)
                .child("-"),
        )
        .child(cell("m", "Month", format!("{:02}", date.month()), 0, 1, 0))
        .child(
            div()
                .pt(px(14.0))
                .text_xs()
                .text_color(t.text_muted)
                .child("-"),
        )
        .child(cell("d", "Day", format!("{:02}", date.day()), 0, 0, 1))
}

/// Compact inline date/time edit readout (`DateEdit` / `TimeEdit` / `DateTimeEdit`).
pub fn date_time_edit(
    t: FluentTheme,
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    icon: &'static str,
    compact: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(if compact { 26.0 } else { 30.0 }))
        .px(px(if compact { 8.0 } else { 10.0 }))
        .rounded(px(5.0))
        .bg(t.bg_input)
        .border_1()
        .border_color(t.border_control)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .cursor_pointer()
        .hover(move |s| s.border_color(t.accent))
        .on_click(on_click)
        .child(
            div()
                .text_xs()
                .text_color(t.text_primary)
                .child(text.into()),
        )
        .child(fluent_icon(icon, 12.0, t.text_secondary))
}
