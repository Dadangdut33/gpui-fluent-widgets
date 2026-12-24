use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use crate::components::buttons::{ButtonVariant, push_button};
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;

type WheelDeltaCb = Rc<dyn Fn(i32, &mut Window, &mut App)>;

/// Time selector with optional 12-hour AM/PM mode (`TimePicker` / `AMTimePicker`).
pub fn time_picker_row(
    t: FluentTheme,
    id_prefix: &'static str,
    hour: u32,
    minute: u32,
    use_am_pm: bool,
    on_change: impl Fn(&(u32, u32), &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_change);
    let h_u = (hour + 1) % 24;
    let h_d = (hour + 23) % 24;
    let m_u = (minute + 1) % 60;
    let m_d = (minute + 59) % 60;
    let cb_hu = Rc::clone(&cb);
    let cb_hd = Rc::clone(&cb);
    let cb_mu = Rc::clone(&cb);
    let cb_md = Rc::clone(&cb);
    let cb_hw = Rc::clone(&cb);
    let cb_mw = Rc::clone(&cb);
    let display_h = if use_am_pm {
        match hour % 12 {
            0 => 12,
            v => v,
        }
    } else {
        hour
    };
    let am_pm = if hour < 12 { "AM" } else { "PM" };
    let cb_ap = Rc::clone(&cb);
    type ClickCb = crate::common::tooltip::ClickHandler;
    let col = |id_s: &str,
               label: &str,
               text: String,
               up_cb: ClickCb,
               dn_cb: ClickCb,
               wheel_cb: WheelDeltaCb| {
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
                    .w(px(44.0))
                    .h(px(20.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(t.bg_control_hover))
                    .child(fluent_icon("chevron-up", 11.0, t.text_secondary))
                    .on_click(move |ev, win, cx| up_cb(ev, win, cx)),
            )
            .child(
                div()
                    .id(SharedString::from(format!("{id_prefix}-{id_s}-val")))
                    .min_w(px(46.0))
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
                            wheel_cb(1, win, cx);
                        } else if dir < 0.0 {
                            wheel_cb(-1, win, cx);
                        }
                    })
                    .child(text),
            )
            .child(
                div()
                    .id(SharedString::from(format!("{id_prefix}-{id_s}-dn")))
                    .w(px(44.0))
                    .h(px(20.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(t.bg_control_hover))
                    .child(fluent_icon("chevron-down", 11.0, t.text_secondary))
                    .on_click(move |ev, win, cx| dn_cb(ev, win, cx)),
            )
    };
    div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(col(
            "h",
            "Hour",
            format!("{display_h:02}"),
            Box::new(move |_, w, cx| cb_hu(&(h_u, minute), w, cx)),
            Box::new(move |_, w, cx| cb_hd(&(h_d, minute), w, cx)),
            Rc::new(move |d, w, cx| {
                let nh = if d > 0 { h_u } else { h_d };
                cb_hw(&(nh, minute), w, cx);
            }),
        ))
        .child(div().pt(px(14.0)).text_xs().text_color(t.text_muted).child(":"))
        .child(col(
            "m",
            "Min",
            format!("{minute:02}"),
            Box::new(move |_, w, cx| cb_mu(&(hour, m_u), w, cx)),
            Box::new(move |_, w, cx| cb_md(&(hour, m_d), w, cx)),
            Rc::new(move |d, w, cx| {
                let nm = if d > 0 { m_u } else { m_d };
                cb_mw(&(hour, nm), w, cx);
            }),
        ))
        .when(use_am_pm, |d| {
            d.child(
                div()
                    .pt(px(14.0))
                    .child(
                        div()
                            .id(SharedString::from(format!("{id_prefix}-ampm")))
                            .h(px(30.0))
                            .px(px(10.0))
                            .rounded(px(5.0))
                            .bg(t.bg_control)
                            .border_1()
                            .border_color(t.border_control)
                            .flex()
                            .items_center()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.accent)
                            .cursor_pointer()
                            .hover(move |s| s.bg(t.bg_control_hover))
                            .on_click(move |_, w, cx| cb_ap(&((hour + 12) % 24, minute), w, cx))
                            .child(am_pm),
                    ),
            )
        })
}

/// Cyclic wheel column selector (`CycleListWidget`) supporting clicks AND mouse-wheel scrolling.
pub fn cycle_list_widget(
    t: FluentTheme,
    id_prefix: &'static str,
    items: &[String],
    selected_index: usize,
    on_select: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_select);
    let len = items.len();
    let cur = if len == 0 {
        0
    } else {
        selected_index.min(len - 1)
    };
    let prev = if len == 0 { 0 } else { (cur + len - 1) % len };
    let next = if len == 0 { 0 } else { (cur + 1) % len };
    let cb_u = Rc::clone(&cb);
    let cb_d = Rc::clone(&cb);
    let cb_prev_item = Rc::clone(&cb);
    let cb_next_item = Rc::clone(&cb);
    let cb_wheel = Rc::clone(&cb);

    div()
        .w(px(96.0))
        .p(px(4.0))
        .rounded(px(6.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .flex_col()
        .items_center()
        .gap(px(2.0))
        .on_scroll(move |ev: &ScrollEvent, w, cx| {
            if len == 0 {
                return;
            }
            cx.stop_propagation();
            let dy = match ev.delta {
                ScrollDelta::Lines(l) => l.y,
                ScrollDelta::Pixels(p) => f32::from(p.y),
            };
            if dy > 0.0 {
                cb_wheel(&prev, w, cx);
            } else if dy < 0.0 {
                cb_wheel(&next, w, cx);
            }
        })
        .child(
            div()
                .id(SharedString::from(format!("{id_prefix}-up")))
                .w_full()
                .h(px(24.0))
                .rounded(px(4.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control_hover))
                .child(fluent_icon("chevron-up", 12.0, t.text_muted))
                .on_click(move |_, w, cx| cb_u(&prev, w, cx)),
        )
        .when(len > 0, |d| {
            d.child(
                div()
                    .id(SharedString::from(format!("{id_prefix}-prev-item")))
                    .w_full()
                    .py(px(3.0))
                    .rounded(px(4.0))
                    .text_size(px(11.0))
                    .text_color(t.text_muted)
                    .flex()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(t.bg_control_hover).text_color(t.text_secondary))
                    .on_click(move |_, w, cx| cb_prev_item(&prev, w, cx))
                    .child(items[prev].clone()),
            )
            .child(
                div()
                    .w_full()
                    .py(px(5.0))
                    .rounded(px(4.0))
                    .bg(t.bg_control)
                    .border_1()
                    .border_color(t.border_subtle)
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.accent)
                    .flex()
                    .justify_center()
                    .child(items[cur].clone()),
            )
            .child(
                div()
                    .id(SharedString::from(format!("{id_prefix}-next-item")))
                    .w_full()
                    .py(px(3.0))
                    .rounded(px(4.0))
                    .text_size(px(11.0))
                    .text_color(t.text_muted)
                    .flex()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(t.bg_control_hover).text_color(t.text_secondary))
                    .on_click(move |_, w, cx| cb_next_item(&next, w, cx))
                    .child(items[next].clone()),
            )
        })
        .child(
            div()
                .id(SharedString::from(format!("{id_prefix}-dn")))
                .w_full()
                .h(px(24.0))
                .rounded(px(4.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control_hover))
                .child(fluent_icon("chevron-down", 12.0, t.text_muted))
                .on_click(move |_, w, cx| cb_d(&next, w, cx)),
        )
}

/// Compact popup trigger button for `TimePicker`, styled to match
/// [`calendar_picker_trigger`](super::calendar_picker_trigger).
pub fn time_picker_trigger(
    t: FluentTheme,
    id: impl Into<ElementId>,
    hour: u32,
    minute: u32,
    use_am_pm: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let formatted = if use_am_pm {
        let h12 = match hour % 12 {
            0 => 12,
            v => v,
        };
        let suffix = if hour < 12 { "AM" } else { "PM" };
        format!("{h12:02}:{minute:02} {suffix}")
    } else {
        format!("{:02}:{:02}", hour % 24, minute % 60)
    };
    div()
        .id(id)
        .h(px(30.0))
        .px(px(10.0))
        .min_w(px(148.0))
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
        .child(div().text_xs().text_color(t.text_primary).child(formatted))
        .child(fluent_icon("clock", 13.0, t.text_secondary))
        .on_click(on_click)
}

/// Interactive wheel-column popup panel for `TimePicker` (24-hour or 12-hour AM/PM)
/// matching `DatePicker` / `CalendarPicker` popup workflow with Apply & Cancel actions.
#[allow(clippy::too_many_arguments)]
pub fn time_picker_panel(
    t: FluentTheme,
    id_prefix: &'static str,
    hour: u32,
    minute: u32,
    use_am_pm: bool,
    on_change: impl Fn(&(u32, u32), &mut Window, &mut App) + 'static,
    on_confirm: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_cancel: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_change);
    let h24 = hour % 24;
    let min = minute % 60;
    let is_pm = h24 >= 12;

    let hour_items: Vec<String> = if use_am_pm {
        (1..=12).map(|h| format!("{h:02}")).collect()
    } else {
        (0..24).map(|h| format!("{h:02}")).collect()
    };
    let hour_idx = if use_am_pm {
        match h24 % 12 {
            0 => 11,
            v => (v - 1) as usize,
        }
    } else {
        h24 as usize
    };
    let min_items: Vec<String> = (0..60).map(|m| format!("{m:02}")).collect();

    let cb_h = Rc::clone(&cb);
    let cb_m = Rc::clone(&cb);
    let mut cols: Vec<AnyElement> = vec![
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(4.0))
            .child(
                div()
                    .text_size(px(10.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text_muted)
                    .child("Hour"),
            )
            .child(cycle_list_widget(
                t,
                if use_am_pm { "tp-h12" } else { "tp-h24" },
                &hour_items,
                hour_idx,
                move |idx, w, cx| {
                    let next_h = if use_am_pm {
                        let base12 = ((*idx as u32) + 1) % 12;
                        if is_pm { base12 + 12 } else { base12 }
                    } else {
                        (*idx as u32) % 24
                    };
                    cb_h(&(next_h, min), w, cx);
                },
            ))
            .into_any_element(),
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(4.0))
            .child(
                div()
                    .text_size(px(10.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text_muted)
                    .child("Minute"),
            )
            .child(cycle_list_widget(
                t,
                "tp-min",
                &min_items,
                min as usize,
                move |idx, w, cx| {
                    cb_m(&(h24, (*idx as u32) % 60), w, cx);
                },
            ))
            .into_any_element(),
    ];

    if use_am_pm {
        let cb_ap = Rc::clone(&cb);
        let ap_items = vec!["AM".to_string(), "PM".to_string()];
        cols.push(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(4.0))
                .child(
                    div()
                        .text_size(px(10.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_muted)
                        .child("Period"),
                )
                .child(cycle_list_widget(
                    t,
                    "tp-ap",
                    &ap_items,
                    usize::from(is_pm),
                    move |idx, w, cx| {
                        let want_pm = *idx == 1;
                        let base12 = h24 % 12;
                        let next_h = if want_pm { base12 + 12 } else { base12 };
                        cb_ap(&(next_h, min), w, cx);
                    },
                ))
                .into_any_element(),
        );
    }

    let _ = id_prefix;
    picker_panel(t, cols, on_confirm, on_cancel)
}

/// Column-picker popover container (`PickerPanel`) with Apply & Cancel actions.
pub fn picker_panel(
    t: FluentTheme,
    columns: Vec<AnyElement>,
    on_confirm: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_cancel: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    div()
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
                .justify_center()
                .gap(px(8.0))
                .children(columns),
        )
        .child(
            div()
                .pt(px(6.0))
                .border_t_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .justify_end()
                .gap(px(6.0))
                .child(push_button(
                    t,
                    "pp-cancel",
                    "Cancel",
                    ButtonVariant::Standard,
                    on_cancel,
                ))
                .child(push_button(
                    t,
                    "pp-ok",
                    "Apply",
                    ButtonVariant::Primary,
                    on_confirm,
                )),
        )
}
