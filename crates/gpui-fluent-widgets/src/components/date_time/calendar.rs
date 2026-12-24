use super::date_picker::{DateFormat, days_in_month};
use crate::common::anim::fluent_fade_in;
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use chrono::{Datelike, NaiveDate};
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;

/// Drilldown level for `CalendarView` (`DayCalendarView`, `MonthCalendarView`, `YearCalendarView`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalendarViewMode {
    #[default]
    Day,
    Month,
    Year,
}

const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

type DateSelectCb = Rc<dyn Fn(&NaiveDate, &mut Window, &mut App)>;

fn calendar_day_grid(
    t: FluentTheme,
    id_prefix: &'static str,
    year: i32,
    month: u32,
    selected: NaiveDate,
    on_select: DateSelectCb,
) -> Div {
    let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap_or(selected);
    let dim = days_in_month(year, month);
    let start_offset = first.weekday().num_days_from_sunday();
    let prev_month_last = first.pred_opt();
    let today = chrono::Local::now().date_naive();

    let mut grid = div().w_full().flex().flex_col().gap(px(4.0));
    let mut header_days = div().w_full().flex().items_center().justify_between();
    for wd in ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"] {
        header_days = header_days.child(
            div()
                .w(px(34.0))
                .text_size(px(10.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_muted)
                .flex()
                .justify_center()
                .child(wd),
        );
    }
    grid = grid.child(header_days);

    let total_cells = ((start_offset + dim).div_ceil(7)) * 7;
    let mut day_idx = 0u32;
    while day_idx < total_cells {
        let mut row = div().w_full().flex().items_center().justify_between();
        for col in 0..7 {
            let cell = day_idx + col;
            if cell < start_offset {
                let d_num = prev_month_last
                    .map(|p| p.day().saturating_sub(start_offset - cell - 1))
                    .unwrap_or(1);
                row = row.child(
                    div()
                        .w(px(34.0))
                        .h(px(30.0))
                        .rounded(px(999.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xs()
                        .text_color(t.text_muted)
                        .opacity(0.45)
                        .child(format!("{d_num}")),
                );
                continue;
            }
            if cell >= start_offset + dim {
                let d_num = cell - (start_offset + dim) + 1;
                row = row.child(
                    div()
                        .w(px(34.0))
                        .h(px(30.0))
                        .rounded(px(999.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xs()
                        .text_color(t.text_muted)
                        .opacity(0.45)
                        .child(format!("{d_num}")),
                );
                continue;
            }
            let d_num = cell - start_offset + 1;
            let date = NaiveDate::from_ymd_opt(year, month, d_num).unwrap_or(selected);
            let is_sel = date == selected;
            let is_today = date == today;
            let cb_c = Rc::clone(&on_select);
            row = row.child(
                div()
                    .id(SharedString::from(format!(
                        "{id_prefix}-cal-{year}-{month}-{d_num}"
                    )))
                    .w(px(34.0))
                    .h(px(30.0))
                    .rounded(px(999.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .cursor_pointer()
                    .when(is_sel, |d| {
                        d.bg(t.accent)
                            .text_color(t.accent_text)
                            .font_weight(FontWeight::SEMIBOLD)
                    })
                    .when(!is_sel && is_today, |d| {
                        d.border_1()
                            .border_color(t.accent)
                            .text_color(t.accent)
                            .font_weight(FontWeight::SEMIBOLD)
                            .hover(move |s| s.bg(t.bg_control_hover))
                    })
                    .when(!is_sel && !is_today, |d| {
                        d.text_color(t.text_primary)
                            .hover(move |s| s.bg(t.bg_control_hover))
                    })
                    .on_click(move |_, win, cx| cb_c(&date, win, cx))
                    .child(format!("{d_num}")),
            );
        }
        grid = grid.child(row);
        day_idx += 7;
    }
    grid
}

/// Interactive month calendar grid (`CalendarView` / `FastCalendarView`).
pub fn calendar_view(
    t: FluentTheme,
    year: i32,
    month: u32,
    selected: NaiveDate,
    on_select: impl Fn(&NaiveDate, &mut Window, &mut App) + 'static,
    on_month_delta: impl Fn(&i32, &mut Window, &mut App) + 'static,
) -> Div {
    let cb_sel: DateSelectCb = Rc::new(on_select);
    let cb_m = Rc::new(on_month_delta);
    let cb_prev = Rc::clone(&cb_m);
    let cb_next = Rc::clone(&cb_m);
    let month_name = MONTH_NAMES
        .get((month.saturating_sub(1)) as usize)
        .copied()
        .unwrap_or("Month");

    div()
        .w(px(276.0))
        .p(px(12.0))
        .rounded(px(8.0))
        .bg(t.bg_popup)
        .border_1()
        .border_color(t.border_control)
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_primary)
                        .child(format!("{month_name} {year}")),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .child(
                            div()
                                .id("cal-prev")
                                .w(px(26.0))
                                .h(px(26.0))
                                .rounded(px(4.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(t.bg_control_hover))
                                .child(fluent_icon("chevron-left", 13.0, t.text_secondary))
                                .on_click(move |_, win, cx| cb_prev(&-1, win, cx)),
                        )
                        .child(
                            div()
                                .id("cal-next")
                                .w(px(26.0))
                                .h(px(26.0))
                                .rounded(px(4.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(t.bg_control_hover))
                                .child(fluent_icon("chevron-right", 13.0, t.text_secondary))
                                .on_click(move |_, win, cx| cb_next(&1, win, cx)),
                        ),
                ),
        )
        .child(calendar_day_grid(t, "cv", year, month, selected, cb_sel))
}

/// Month-grid drilldown selector (`MonthCalendarView`).
pub fn month_calendar_grid(
    t: FluentTheme,
    id_prefix: &'static str,
    selected_month: u32,
    on_select: impl Fn(&u32, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_select);
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let mut rows = div().w_full().flex().flex_col().gap(px(6.0));
    for r in 0..3 {
        let mut row = div().w_full().flex().items_center().gap(px(6.0));
        for c in 0..4 {
            let m = (r * 4 + c + 1) as u32;
            let active = m == selected_month;
            let cb_c = Rc::clone(&cb);
            row = row.child(
                div()
                    .id(SharedString::from(format!("{id_prefix}-m-{m}")))
                    .flex_1()
                    .h(px(40.0))
                    .rounded(px(6.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .cursor_pointer()
                    .when(active, |d| {
                        d.bg(t.accent)
                            .text_color(t.accent_text)
                            .font_weight(FontWeight::SEMIBOLD)
                    })
                    .when(!active, |d| {
                        d.text_color(t.text_primary)
                            .hover(move |s| s.bg(t.bg_control_hover))
                    })
                    .child(months[(m - 1) as usize])
                    .on_click(move |_, w, cx| cb_c(&m, w, cx)),
            );
        }
        rows = rows.child(row);
    }
    rows
}

/// Decade year-grid drilldown selector (`YearCalendarView`).
pub fn year_calendar_grid(
    t: FluentTheme,
    id_prefix: &'static str,
    center_year: i32,
    selected_year: i32,
    on_select: impl Fn(&i32, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_select);
    let start = center_year - (center_year.rem_euclid(10));
    let mut rows = div().w_full().flex().flex_col().gap(px(6.0));
    for r in 0..3 {
        let mut row = div().w_full().flex().items_center().gap(px(6.0));
        for c in 0..4 {
            let y = start + r * 4 + c;
            let active = y == selected_year;
            let in_decade = y < start + 10;
            let cb_c = Rc::clone(&cb);
            row = row.child(
                div()
                    .id(SharedString::from(format!("{id_prefix}-y-{y}")))
                    .flex_1()
                    .h(px(40.0))
                    .rounded(px(6.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .cursor_pointer()
                    .when(active, |d| {
                        d.bg(t.accent)
                            .text_color(t.accent_text)
                            .font_weight(FontWeight::SEMIBOLD)
                    })
                    .when(!active, |d| {
                        d.text_color(if in_decade {
                            t.text_primary
                        } else {
                            t.text_muted
                        })
                        .hover(move |s| s.bg(t.bg_control_hover))
                    })
                    .child(format!("{y}"))
                    .on_click(move |_, w, cx| cb_c(&y, w, cx)),
            );
        }
        rows = rows.child(row);
    }
    rows
}

/// Unified single-card drilldown calendar switching smoothly between `Day`, `Month`, and `Year`
/// views with working prev/next navigation in every mode and a quick "Today" action.
#[allow(clippy::too_many_arguments)]
pub fn calendar_drilldown_view(
    t: FluentTheme,
    id_prefix: &'static str,
    mode: CalendarViewMode,
    year: i32,
    month: u32,
    selected: NaiveDate,
    on_mode: impl Fn(&CalendarViewMode, &mut Window, &mut App) + 'static,
    on_select: impl Fn(&NaiveDate, &mut Window, &mut App) + 'static,
    on_month_delta: impl Fn(&i32, &mut Window, &mut App) + 'static,
) -> Div {
    let cb_mode = Rc::new(on_mode);
    let cb_sel: DateSelectCb = Rc::new(on_select);
    let cb_delta = Rc::new(on_month_delta);
    let next_mode = match mode {
        CalendarViewMode::Day => CalendarViewMode::Month,
        CalendarViewMode::Month => CalendarViewMode::Year,
        CalendarViewMode::Year => CalendarViewMode::Day,
    };
    let month_name = MONTH_NAMES
        .get((month.saturating_sub(1)) as usize)
        .copied()
        .unwrap_or("Month");
    let header_label = match mode {
        CalendarViewMode::Day => format!("{month_name} {year}"),
        CalendarViewMode::Month => format!("{year}"),
        CalendarViewMode::Year => {
            let start = year - year.rem_euclid(10);
            format!("{start} – {}", start + 9)
        }
    };
    let nav_step_months = match mode {
        CalendarViewMode::Day => 1,
        CalendarViewMode::Month => 12,
        CalendarViewMode::Year => 120,
    };
    let cb_m_hdr = Rc::clone(&cb_mode);
    let cb_prev = Rc::clone(&cb_delta);
    let cb_next = Rc::clone(&cb_delta);
    let cb_today = Rc::clone(&cb_sel);

    let mode_key = match mode {
        CalendarViewMode::Day => "day",
        CalendarViewMode::Month => "month",
        CalendarViewMode::Year => "year",
    };

    let body = match mode {
        CalendarViewMode::Day => {
            let cs = Rc::clone(&cb_sel);
            calendar_day_grid(t, id_prefix, year, month, selected, cs)
        }
        CalendarViewMode::Month => {
            let cm = Rc::clone(&cb_mode);
            let cd = Rc::clone(&cb_delta);
            month_calendar_grid(t, id_prefix, month, move |m, w, cx| {
                let delta = *m as i32 - month as i32;
                cd(&delta, w, cx);
                cm(&CalendarViewMode::Day, w, cx);
            })
        }
        CalendarViewMode::Year => {
            let cm = Rc::clone(&cb_mode);
            let cd = Rc::clone(&cb_delta);
            year_calendar_grid(t, id_prefix, year, year, move |y, w, cx| {
                let delta = (*y - year) * 12;
                cd(&delta, w, cx);
                cm(&CalendarViewMode::Month, w, cx);
            })
        }
    };

    div()
        .w(px(284.0))
        .p(px(12.0))
        .rounded(px(8.0))
        .bg(t.bg_popup)
        .border_1()
        .border_color(t.border_control)
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .child(
                    div()
                        .id(SharedString::from(format!("{id_prefix}-mode-btn")))
                        .px(px(8.0))
                        .py(px(4.0))
                        .rounded(px(5.0))
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_primary)
                        .cursor_pointer()
                        .hover(move |s| s.bg(t.bg_control_hover).text_color(t.accent))
                        .child(header_label)
                        .on_click(move |_, w, cx| cb_m_hdr(&next_mode, w, cx)),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .child(
                            div()
                                .id(SharedString::from(format!("{id_prefix}-prev")))
                                .w(px(26.0))
                                .h(px(26.0))
                                .rounded(px(4.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(t.bg_control_hover))
                                .child(fluent_icon("chevron-left", 13.0, t.text_secondary))
                                .on_click(move |_, w, cx| cb_prev(&-nav_step_months, w, cx)),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("{id_prefix}-next")))
                                .w(px(26.0))
                                .h(px(26.0))
                                .rounded(px(4.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(t.bg_control_hover))
                                .child(fluent_icon("chevron-right", 13.0, t.text_secondary))
                                .on_click(move |_, w, cx| cb_next(&nav_step_months, w, cx)),
                        ),
                ),
        )
        .child(fluent_fade_in(
            t.motion,
            SharedString::from(format!("{id_prefix}-view-{mode_key}-{year}-{month}")),
            120.0,
            body,
        ))
        .child(
            div()
                .pt(px(6.0))
                .border_t_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(t.text_muted)
                        .child(format!("Selected: {}", DateFormat::Ymd.format(selected))),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("{id_prefix}-today")))
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px(4.0))
                        .text_size(px(11.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.accent)
                        .cursor_pointer()
                        .hover(move |s| s.bg(t.bg_control_hover))
                        .on_click(move |_, w, cx| {
                            let today = chrono::Local::now().date_naive();
                            cb_today(&today, w, cx);
                        })
                        .child("Today"),
                ),
        )
}
