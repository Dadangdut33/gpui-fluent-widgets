use crate::common::color::rgba_with_alpha;
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

thread_local! {
    static TAB_ANIM_PROGRESS: Cell<f32> = const { Cell::new(1.0) };
}

/// Sets the active-tab underline glide progress (`0.0..=1.0`) for `pivot_tab`.
pub fn set_current_tab_anim_progress(p: f32) {
    TAB_ANIM_PROGRESS.with(|c| c.set(p.clamp(0.0, 1.0)));
}

/// Item descriptor for the animated underline [`pivot_bar`] (`Pivot` / `PivotItem`).
#[derive(Debug, Clone)]
pub struct PivotItem {
    pub id: String,
    pub label: String,
    pub icon: Option<&'static str>,
    pub badge: Option<String>,
    pub disabled: bool,
}

impl PivotItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            badge: None,
            disabled: false,
        }
    }

    pub fn with_icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(Default)]
struct PivotLayoutCache {
    bar_origin_x: f32,
    tab_spans: HashMap<String, (f32, f32)>,
}

type PivotSelectCallback = Rc<dyn Fn(&String, &mut Window, &mut App)>;

/// Stateful animated underline Pivot bar (`Pivot`) whose bottom accent indicator glides and morphs
/// smoothly across tabs using Fluent spring physics (`t.motion.spring`).
#[derive(IntoElement)]
pub struct FluentPivotBar {
    theme: FluentTheme,
    id_prefix: SharedString,
    items: Vec<PivotItem>,
    active_id: String,
    with_bottom_border: bool,
    on_select: PivotSelectCallback,
}

impl FluentPivotBar {
    /// Toggles the subtle 1px horizontal divider border beneath the Pivot bar (default `true`).
    pub fn with_bottom_border(mut self, show: bool) -> Self {
        self.with_bottom_border = show;
        self
    }
}

impl RenderOnce for FluentPivotBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = self.theme;
        let prefix = self.id_prefix;
        let state_key = ElementId::Name(SharedString::from(format!("fluent-pivot-state-{prefix}")));
        let layout_state: Entity<Rc<RefCell<PivotLayoutCache>>> = window.use_keyed_state(
            state_key,
            cx,
            |_, _| Rc::new(RefCell::new(PivotLayoutCache::default())),
        );
        let cache = Rc::clone(layout_state.read(cx));

        let measured_span = cache.borrow().tab_spans.get(&self.active_id).copied();

        let cache_bar = Rc::clone(&cache);
        let bar_canvas = canvas(
            move |bounds, _win, _cx| {
                cache_bar.borrow_mut().bar_origin_x = f32::from(bounds.origin.x);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();

        let mut row = div()
            .relative()
            .w_full()
            .flex()
            .items_center()
            .gap(px(4.0))
            .when(self.with_bottom_border, |d| {
                d.border_b_1().border_color(t.border_subtle)
            })
            .child(bar_canvas);

        for item in &self.items {
            let is_active = item.id == self.active_id;
            let disabled = item.disabled;
            let item_id = item.id.clone();
            let item_id_meas = item.id.clone();
            let cb = Rc::clone(&self.on_select);
            let cache_tab = Rc::clone(&cache);

            let tab_meas = canvas(
                move |bounds, win, _cx| {
                    let mut st = cache_tab.borrow_mut();
                    let rel_x = (f32::from(bounds.origin.x) - st.bar_origin_x).max(0.0);
                    let w = f32::from(bounds.size.width).max(12.0);
                    let changed = st.tab_spans.get(&item_id_meas).is_none_or(|(px_x, px_w)| {
                        (px_x - rel_x).abs() > 0.5 || (px_w - w).abs() > 0.5
                    });
                    if changed {
                        st.tab_spans.insert(item_id_meas.clone(), (rel_x, w));
                        if is_active {
                            win.refresh();
                        }
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0();

            let mut tab = div()
                .id(SharedString::from(format!("{prefix}-tab-{}", item.id)))
                .relative()
                .h(px(38.0))
                .px(px(12.0))
                .rounded_t(px(5.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(tab_meas)
                .when(disabled, |d| d.opacity(0.45).cursor_not_allowed())
                .when(!disabled, |d| {
                    d.cursor_pointer()
                        .when(!is_active, |d| {
                            d.hover(move |s| s.bg(rgba_with_alpha(t.text_primary, 0.04)))
                        })
                        .on_click(move |_, win, cx| cb(&item_id, win, cx))
                })
                .when_some(item.icon, |d, ic| {
                    d.child(fluent_icon(
                        ic,
                        13.0,
                        if is_active { t.accent } else { t.text_muted },
                    ))
                })
                .child(
                    div()
                        .text_xs()
                        .font_weight(if is_active {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(if is_active {
                            t.text_primary
                        } else {
                            t.text_secondary
                        })
                        .child(item.label.clone()),
                )
                .when_some(item.badge.clone(), |d, b| {
                    d.child(
                        div()
                            .px(px(6.0))
                            .py(px(1.0))
                            .rounded(px(999.0))
                            .bg(if is_active {
                                rgba_with_alpha(t.accent, 0.18)
                            } else {
                                t.bg_control
                            })
                            .text_size(px(10.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(if is_active { t.accent } else { t.text_muted })
                            .child(b),
                    )
                });

            // Frame-0 fallback underline before tab bounds have been measured once
            if is_active && measured_span.is_none() {
                tab = tab.child(
                    div()
                        .absolute()
                        .bottom_0()
                        .left(px(8.0))
                        .right(px(8.0))
                        .h(px(2.5))
                        .rounded(px(2.0))
                        .bg(t.accent),
                );
            }

            row = row.child(tab);
        }

        // Smooth spring-sliding active underline indicator!
        if let Some((target_x, target_w)) = measured_span {
            let inset = 8.0_f32.min(target_w * 0.2);
            let ind_x = target_x + inset;
            let ind_w = (target_w - inset * 2.0).max(12.0);
            let indicator = div()
                .absolute()
                .bottom_0()
                .h(px(2.5))
                .child(
                    div()
                        .h_full()
                        .rounded(px(2.0))
                        .bg(t.accent)
                        .with_spring(
                            SharedString::from(format!("{prefix}-pivot-ind-w")),
                            t.motion.spring(ind_w),
                            |el, w| el.w(px(w.max(6.0))),
                        ),
                )
                .with_spring(
                    SharedString::from(format!("{prefix}-pivot-ind-x")),
                    t.motion.spring(ind_x),
                    |el, x| el.left(px(x.max(0.0))),
                );
            row = row.child(indicator);
        }

        row
    }
}

/// Animated underline tabbed navigation bar (`Pivot`) with spring-gliding active accent indicator,
/// optional leading icons, count badges, and disabled states.
pub fn pivot_bar(
    t: FluentTheme,
    id_prefix: impl Into<SharedString>,
    items: &[PivotItem],
    active_id: &str,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> FluentPivotBar {
    FluentPivotBar {
        theme: t,
        id_prefix: id_prefix.into(),
        items: items.to_vec(),
        active_id: active_id.to_string(),
        with_bottom_border: true,
        on_select: Rc::new(on_select),
    }
}

/// Horizontal Pivot tab item with animated cyan underline (`Pivot` / `PivotItem`).
pub fn pivot_tab(t: FluentTheme, label: impl Into<SharedString>, active: bool) -> Div {
    let p = TAB_ANIM_PROGRESS.with(|c| c.get());
    let bar_w = 18.0 + 18.0 * p;
    div()
        .relative()
        .px(px(12.0))
        .py(px(7.0))
        .cursor_pointer()
        .text_xs()
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .text_color(if active {
            t.text_primary
        } else {
            t.text_secondary
        })
        .hover(move |s| s.text_color(t.text_primary))
        .child(label.into())
        .when(active, |d| {
            d.child(
                div()
                    .absolute()
                    .bottom(px(0.0))
                    .left(px(12.0))
                    .w(px(bar_w))
                    .h(px(2.5))
                    .rounded(px(2.0))
                    .bg(t.accent),
            )
        })
}
