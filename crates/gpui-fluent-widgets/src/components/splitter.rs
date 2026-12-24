use crate::common::color::rgba_with_alpha;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::cell::RefCell;
use std::rc::Rc;

/// Orientation of a resizable [`fluent_splitter`] container.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SplitterOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// Configuration for an individual pane inside a [`fluent_splitter`].
#[derive(Debug, Clone, Copy)]
pub struct SplitterPaneSpec {
    pub default_pct: f32,
    pub min_pct: f32,
    pub max_pct: f32,
    pub collapsible: bool,
}

impl Default for SplitterPaneSpec {
    fn default() -> Self {
        Self {
            default_pct: 50.0,
            min_pct: 12.0,
            max_pct: 88.0,
            collapsible: false,
        }
    }
}

impl SplitterPaneSpec {
    pub fn new(default_pct: f32, min_pct: f32, max_pct: f32) -> Self {
        Self {
            default_pct,
            min_pct,
            max_pct,
            collapsible: false,
        }
    }

    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }
}

/// Visual configuration for [`fluent_splitter`].
#[derive(Debug, Clone, Copy)]
pub struct SplitterConfig {
    pub orientation: SplitterOrientation,
    pub line_size_px: f32,
    pub with_handle: bool,
    pub height_px: f32,
}

impl Default for SplitterConfig {
    fn default() -> Self {
        Self {
            orientation: SplitterOrientation::Horizontal,
            line_size_px: 4.0,
            with_handle: true,
            height_px: 240.0,
        }
    }
}

/// Persistent pane sizes for a multi-pane [`fluent_splitter`].
#[derive(Debug, Clone)]
pub struct SplitterState {
    pub specs: Vec<SplitterPaneSpec>,
    pub sizes_pct: Vec<f32>,
    pub collapsed: Vec<bool>,
}

impl SplitterState {
    pub fn new(specs: Vec<SplitterPaneSpec>) -> Self {
        let total: f32 = specs.iter().map(|s| s.default_pct).sum::<f32>().max(1.0);
        let sizes_pct = specs.iter().map(|s| s.default_pct * 100.0 / total).collect();
        let collapsed = vec![false; specs.len()];
        Self {
            specs,
            sizes_pct,
            collapsed,
        }
    }

    pub fn reset(&mut self) {
        let total: f32 = self
            .specs
            .iter()
            .map(|s| s.default_pct)
            .sum::<f32>()
            .max(1.0);
        self.sizes_pct = self
            .specs
            .iter()
            .map(|s| s.default_pct * 100.0 / total)
            .collect();
        self.collapsed.fill(false);
    }

    pub fn toggle_collapse(&mut self, index: usize) {
        if index >= self.specs.len() || !self.specs[index].collapsible {
            return;
        }
        let neighbor = if index + 1 < self.specs.len() {
            index + 1
        } else if index > 0 {
            index - 1
        } else {
            return;
        };
        if self.collapsed[index] {
            let restore = self.specs[index].default_pct.clamp(
                self.specs[index].min_pct,
                (self.sizes_pct[neighbor] - self.specs[neighbor].min_pct).max(self.specs[index].min_pct),
            );
            let taken = (self.sizes_pct[neighbor] - self.specs[neighbor].min_pct)
                .max(0.0)
                .min(restore);
            self.sizes_pct[index] = taken;
            self.sizes_pct[neighbor] -= taken;
            self.collapsed[index] = false;
        } else {
            let freed = self.sizes_pct[index];
            self.sizes_pct[index] = 0.0;
            self.sizes_pct[neighbor] += freed;
            self.collapsed[index] = true;
        }
    }

    /// Resizes the pair `(handle_idx, handle_idx + 1)` by `delta_pct` starting from `start_pair`.
    pub fn apply_drag(&mut self, handle_idx: usize, start_pair: (f32, f32), delta_pct: f32) {
        if handle_idx + 1 >= self.specs.len() {
            return;
        }
        let a = handle_idx;
        let b = handle_idx + 1;
        let combined = start_pair.0 + start_pair.1;
        let sa = self.specs[a];
        let sb = self.specs[b];

        let raw_a = start_pair.0 + delta_pct;
        if sa.collapsible && raw_a < sa.min_pct * 0.45 {
            self.sizes_pct[a] = 0.0;
            self.sizes_pct[b] = combined;
            self.collapsed[a] = true;
            self.collapsed[b] = false;
            return;
        }
        if sb.collapsible && (combined - raw_a) < sb.min_pct * 0.45 {
            self.sizes_pct[a] = combined;
            self.sizes_pct[b] = 0.0;
            self.collapsed[a] = false;
            self.collapsed[b] = true;
            return;
        }

        let min_a = sa.min_pct.max(combined - sb.max_pct);
        let max_a = sa.max_pct.min(combined - sb.min_pct);
        let next_a = if min_a <= max_a {
            raw_a.clamp(min_a, max_a)
        } else {
            raw_a.clamp(5.0, (combined - 5.0).max(5.0))
        };
        self.sizes_pct[a] = next_a;
        self.sizes_pct[b] = (combined - next_a).max(0.0);
        self.collapsed[a] = false;
        self.collapsed[b] = false;
    }
}

type SplitterUpdateCb = Rc<dyn Fn(usize, (f32, f32), f32, &mut Window, &mut App)>;

struct ActiveSplitterDrag {
    window: AnyWindowHandle,
    orientation: SplitterOrientation,
    handle_idx: usize,
    start_pos: f32,
    total_px: f32,
    start_pair: (f32, f32),
    on_drag: SplitterUpdateCb,
}

thread_local! {
    static ACTIVE_SPLITTER_DRAG: RefCell<Option<ActiveSplitterDrag>> =
        const { RefCell::new(None) };
}

/// Root window mouse-move hook enabling smooth drag resizing on [`fluent_splitter`] handles even
/// when the cursor leaves the thin separator strip.
pub fn handle_splitter_drag_move(ev: &MouseMoveEvent, window: &mut Window, cx: &mut App) -> bool {
    let maybe = ACTIVE_SPLITTER_DRAG.with(|c| {
        let borrow = c.borrow();
        borrow.as_ref().map(|d| {
            (
                d.window,
                d.orientation,
                d.handle_idx,
                d.start_pos,
                d.total_px,
                d.start_pair,
                Rc::clone(&d.on_drag),
            )
        })
    });
    let Some((win_handle, orient, handle_idx, start_pos, total_px, start_pair, on_drag)) = maybe
    else {
        return false;
    };
    if win_handle.window_id() != window.window_handle().window_id() {
        return false;
    }
    if ev.pressed_button != Some(MouseButton::Left) {
        ACTIVE_SPLITTER_DRAG.with(|c| *c.borrow_mut() = None);
        return false;
    }
    let cur = match orient {
        SplitterOrientation::Horizontal => f32::from(ev.position.x),
        SplitterOrientation::Vertical => f32::from(ev.position.y),
    };
    let delta_pct = ((cur - start_pos) / total_px.max(40.0)) * 100.0;
    window.defer(cx, move |win, cx| {
        on_drag(handle_idx, start_pair, delta_pct, win, cx);
        win.refresh();
    });
    true
}

/// Ends any active [`fluent_splitter`] drag on mouse release.
pub fn end_splitter_drag() -> bool {
    ACTIVE_SPLITTER_DRAG.with(|c| c.borrow_mut().take().is_some())
}

/// Interactive multi-pane `Splitter` supporting horizontal and vertical layouts,
/// min/max constraints, collapsible panes, draggable grip handles, and double-click reset/collapse.
#[allow(clippy::too_many_arguments)]
pub fn fluent_splitter(
    t: FluentTheme,
    id_prefix: &'static str,
    state: &SplitterState,
    config: SplitterConfig,
    panes: Vec<AnyElement>,
    on_drag: impl Fn(usize, (f32, f32), f32, &mut Window, &mut App) + 'static,
    on_double_click: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let is_horiz = config.orientation == SplitterOrientation::Horizontal;
    let on_drag_rc: SplitterUpdateCb = Rc::new(on_drag);
    let on_dbl_rc = Rc::new(on_double_click);
    let container_extent = Rc::new(RefCell::new(480.0_f32));
    let extent_writer = Rc::clone(&container_extent);

    let mut row = div()
        .relative()
        .w_full()
        .h(px(config.height_px))
        .rounded(px(8.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .overflow_hidden()
        .flex()
        .when(is_horiz, |d| d.flex_row())
        .when(!is_horiz, |d| d.flex_col())
        .child(
            canvas(
                move |bounds, _win, _cx| {
                    let ext = if is_horiz {
                        f32::from(bounds.size.width)
                    } else {
                        f32::from(bounds.size.height)
                    };
                    *extent_writer.borrow_mut() = ext.max(40.0);
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        );

    let count = panes.len().min(state.sizes_pct.len());
    let handle_thickness = config.line_size_px.clamp(2.0, 14.0);

    for (idx, pane) in panes.into_iter().take(count).enumerate() {
        let pct = (state.sizes_pct[idx] / 100.0).clamp(0.0, 1.0);
        let collapsed = state.collapsed.get(idx).copied().unwrap_or(false);

        let pane_box = if is_horiz {
            div()
                .h_full()
                .w(relative(pct))
                .min_w(px(0.0))
                .overflow_hidden()
        } else {
            div()
                .w_full()
                .h(relative(pct))
                .min_h(px(0.0))
                .overflow_hidden()
        };

        if !collapsed && pct > 0.001 {
            row = row.child(pane_box.child(pane));
        } else {
            row = row.child(pane_box);
        }

        if idx + 1 < count {
            let drag_cb = Rc::clone(&on_drag_rc);
            let dbl_cb = Rc::clone(&on_dbl_rc);
            let ext_read = Rc::clone(&container_extent);
            let pair = (state.sizes_pct[idx], state.sizes_pct[idx + 1]);
            let orient = config.orientation;
            let hit_size = (handle_thickness + 4.0).max(8.0);
            let grip_col = t.text_muted;
            let hover_bg = rgba_with_alpha(t.accent, 0.28);

            let mut handle = div()
                .id(SharedString::from(format!("{id_prefix}-handle-{idx}")))
                .flex_shrink_0()
                .bg(t.border_subtle)
                .flex()
                .items_center()
                .justify_center()
                .hover(move |s| s.bg(hover_bg))
                .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, win, cx| {
                    cx.stop_propagation();
                    if ev.click_count >= 2 {
                        end_splitter_drag();
                        dbl_cb(idx, win, cx);
                        return;
                    }
                    let start_pos = match orient {
                        SplitterOrientation::Horizontal => f32::from(ev.position.x),
                        SplitterOrientation::Vertical => f32::from(ev.position.y),
                    };
                    let total_px = *ext_read.borrow();
                    ACTIVE_SPLITTER_DRAG.with(|c| {
                        *c.borrow_mut() = Some(ActiveSplitterDrag {
                            window: win.window_handle(),
                            orientation: orient,
                            handle_idx: idx,
                            start_pos,
                            total_px,
                            start_pair: pair,
                            on_drag: Rc::clone(&drag_cb),
                        });
                    });
                });

            if is_horiz {
                handle = handle
                    .w(px(hit_size))
                    .h_full()
                    .cursor(CursorStyle::ResizeLeftRight);
                if config.with_handle {
                    handle = handle.child(
                        div()
                            .w(px(3.0))
                            .h(px(28.0))
                            .rounded(px(999.0))
                            .bg(grip_col),
                    );
                }
            } else {
                handle = handle
                    .h(px(hit_size))
                    .w_full()
                    .cursor(CursorStyle::ResizeUpDown);
                if config.with_handle {
                    handle = handle.child(
                        div()
                            .h(px(3.0))
                            .w(px(28.0))
                            .rounded(px(999.0))
                            .bg(grip_col),
                    );
                }
            }

            row = row.child(handle);
        }
    }

    row
}
