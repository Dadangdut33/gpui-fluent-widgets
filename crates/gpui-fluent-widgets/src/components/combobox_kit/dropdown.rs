use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;

// ---------------------------------------------------------------------------
// Combobox (low-level composable primitive)
// ---------------------------------------------------------------------------

/// Position of the active checkmark inside [`combobox_options_list`] /
/// [`fluent_select_dropdown`](super::fluent_select_dropdown).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CheckIconPosition {
    #[default]
    Left,
    Right,
}

/// Option descriptor shared across `Combobox`, `Select`, `MultiSelect`, `Autocomplete`, and `ComboboxPopover`.
#[derive(Debug, Clone)]
pub struct ComboboxOption {
    pub value: String,
    pub label: String,
    pub description: Option<String>,
    pub group: Option<String>,
    pub icon: Option<&'static str>,
    pub disabled: bool,
}

impl ComboboxOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            group: None,
            icon: None,
            disabled: false,
        }
    }

    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn with_group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    pub fn with_icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Keyboard navigation state for [`combobox_options_list`] (`useCombobox` equivalent).
#[derive(Debug, Clone, Default)]
pub struct ComboboxState {
    pub active_index: Option<usize>,
}

impl ComboboxState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn move_next(&mut self, count: usize) {
        if count == 0 {
            self.active_index = None;
            return;
        }
        self.active_index = Some(match self.active_index {
            Some(i) => (i + 1) % count,
            None => 0,
        });
    }

    pub fn move_prev(&mut self, count: usize) {
        if count == 0 {
            self.active_index = None;
            return;
        }
        self.active_index = Some(match self.active_index {
            Some(0) | None => count - 1,
            Some(i) => i - 1,
        });
    }

    pub fn reset(&mut self) {
        self.active_index = None;
    }
}

/// Renders the standard combobox chevron indicator (`Combobox.Chevron`).
pub fn combobox_chevron(t: FluentTheme, is_open: bool) -> Div {
    div()
        .w(px(22.0))
        .h(px(22.0))
        .rounded(px(4.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(t.bg_control_hover))
        .child(fluent_icon(
            if is_open {
                "chevron-up"
            } else {
                "chevron-down"
            },
            12.0,
            t.text_secondary,
        ))
}

/// Header strip inside a [`combobox_dropdown`] (`Combobox.Header`).
pub fn combobox_header(t: FluentTheme, content: impl IntoElement) -> Div {
    div()
        .px(px(10.0))
        .py(px(6.0))
        .border_b_1()
        .border_color(t.border_subtle)
        .text_size(px(11.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(t.text_muted)
        .child(content)
}

/// Footer strip inside a [`combobox_dropdown`] (`Combobox.Footer`).
pub fn combobox_footer(t: FluentTheme, content: impl IntoElement) -> Div {
    div()
        .px(px(10.0))
        .py(px(6.0))
        .border_t_1()
        .border_color(t.border_subtle)
        .text_size(px(11.0))
        .text_color(t.text_muted)
        .child(content)
}

/// Empty-state placeholder inside a [`combobox_dropdown`] (`Combobox.Empty`).
pub fn combobox_empty(t: FluentTheme, message: impl Into<SharedString>) -> Div {
    div()
        .w_full()
        .px(px(12.0))
        .py(px(14.0))
        .flex()
        .items_center()
        .justify_center()
        .text_xs()
        .text_color(t.text_muted)
        .child(message.into())
}

/// Search slot bar mounted inside a [`combobox_dropdown`] (`Combobox.Search`).
pub fn combobox_search_slot(t: FluentTheme, input: impl IntoElement) -> Div {
    div()
        .px(px(6.0))
        .py(px(6.0))
        .border_b_1()
        .border_color(t.border_subtle)
        .child(
            div()
                .h(px(30.0))
                .px(px(8.0))
                .rounded(px(5.0))
                .bg(t.bg_input)
                .border_1()
                .border_color(t.border_control)
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(fluent_icon("search", 12.0, t.text_muted))
                .child(div().flex_1().min_w(px(0.0)).child(input)),
        )
}

/// Scrollable list of grouped/checkable combobox options (`Combobox.Options` + `Combobox.Group` + `Combobox.Option`).
#[allow(clippy::too_many_arguments)]
pub fn combobox_options_list(
    t: FluentTheme,
    id_prefix: &'static str,
    options: &[ComboboxOption],
    selected_values: &[String],
    active_index: Option<usize>,
    check_pos: CheckIconPosition,
    max_height_px: f32,
    empty_message: &str,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let cb = Rc::new(on_select);
    let mut list = div()
        .id(SharedString::from(format!("{id_prefix}-opts")))
        .w_full()
        .max_h(px(max_height_px.max(80.0)))
        .overflow_y_scroll()
        .on_scroll(|_, _, cx| {
            cx.stop_propagation();
        })
        .p(px(4.0))
        .flex()
        .flex_col()
        .gap(px(2.0));

    if options.is_empty() {
        return list.child(combobox_empty(t, empty_message.to_string()));
    }

    let mut last_group: Option<&str> = None;
    for (idx, opt) in options.iter().enumerate() {
        let cur_grp = opt.group.as_deref();
        if cur_grp != last_group
            && let Some(g) = cur_grp
        {
            list = list.child(
                div()
                    .px(px(8.0))
                    .pt(px(if idx == 0 { 3.0 } else { 7.0 }))
                    .pb(px(2.0))
                    .text_size(px(10.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text_muted)
                    .child(g.to_string()),
            );
        }
        last_group = cur_grp;

        let is_selected = selected_values.iter().any(|v| v == &opt.value);
        let is_active = active_index == Some(idx);
        let val = opt.value.clone();
        let cb_c = Rc::clone(&cb);

        let check_el = div()
            .w(px(14.0))
            .flex()
            .justify_center()
            .flex_shrink_0()
            .child(if is_selected {
                fluent_icon("check", 12.0, t.accent).into_any_element()
            } else {
                div().into_any_element()
            });

        let mut row = div()
            .id(SharedString::from(format!("{id_prefix}-opt-{idx}")))
            .relative()
            .w_full()
            .px(px(8.0))
            .py(px(6.0))
            .rounded(px(5.0))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .when(opt.disabled, |d| d.opacity(0.45).cursor_not_allowed())
            .when(!opt.disabled, |d| {
                d.cursor_pointer()
                    .when(is_selected || is_active, |d| d.bg(t.bg_control_hover))
                    .when(!is_selected && !is_active, |d| {
                        d.hover(move |s| s.bg(t.bg_control))
                    })
                    .on_mouse_down(MouseButton::Left, move |_, win, cx| {
                        cx.stop_propagation();
                        cb_c(&val, win, cx);
                    })
            })
            .when(is_selected, |d| {
                d.child(
                    div()
                        .absolute()
                        .left(px(2.0))
                        .top(px(6.0))
                        .bottom(px(6.0))
                        .w(px(3.0))
                        .rounded(px(2.0))
                        .bg(t.accent),
                )
            });

        let mut left = div()
            .flex()
            .items_center()
            .gap(px(7.0))
            .flex_1()
            .min_w(px(0.0));
        if check_pos == CheckIconPosition::Left {
            left = left.child(check_el.into_any_element());
        }
        if let Some(ic) = opt.icon {
            left = left.child(fluent_icon(ic, 13.0, t.text_secondary));
        }
        left = left.child(
            div()
                .flex()
                .flex_col()
                .min_w(px(0.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(if is_selected {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if is_selected {
                            t.text_primary
                        } else {
                            t.text_secondary
                        })
                        .truncate()
                        .child(opt.label.clone()),
                )
                .when_some(opt.description.clone(), |d, desc| {
                    d.child(
                        div()
                            .text_size(px(10.5))
                            .text_color(t.text_muted)
                            .truncate()
                            .child(desc),
                    )
                }),
        );

        row = row.child(left);
        if check_pos == CheckIconPosition::Right && is_selected {
            row = row.child(fluent_icon("check", 12.0, t.accent));
        }
        list = list.child(row);
    }
    list
}

/// Complete Fluent combobox dropdown shell (`Combobox.Dropdown`) composing optional search, header,
/// options body, and footer cleanly inside a single crisp popup surface.
pub fn combobox_dropdown(
    t: FluentTheme,
    search: Option<AnyElement>,
    header: Option<AnyElement>,
    body: impl IntoElement,
    footer: Option<AnyElement>,
) -> Div {
    div()
        .w_full()
        .rounded(px(8.0))
        .bg(t.bg_popup)
        .border_1()
        .border_color(t.border_control)
        .overflow_hidden()
        .flex()
        .flex_col()
        .when_some(search, |d, el| d.child(el))
        .when_some(header, |d, el| d.child(el))
        .child(body)
        .when_some(footer, |d, el| d.child(el))
}
