use gpui::*;
use std::cell::RefCell;
use std::rc::Rc;

// ---------------------------------------------------------------------------
// Global column resize drag state (smooth even when cursor leaves header)
// ---------------------------------------------------------------------------

type ColResizeCb = Rc<dyn Fn(usize, f32, &mut Window, &mut App)>;

pub(super) struct ColResizeSpec {
    pub(super) window: AnyWindowHandle,
    pub(super) col_idx: usize,
    pub(super) start_x: f32,
    pub(super) start_w: f32,
    pub(super) min_w: f32,
    pub(super) max_w: f32,
}

struct ActiveColResize {
    window: AnyWindowHandle,
    col_idx: usize,
    start_x: f32,
    start_w: f32,
    min_w: f32,
    max_w: f32,
    on_width: ColResizeCb,
}

thread_local! {
    static ACTIVE_DATATABLE_RESIZE: RefCell<Option<ActiveColResize>> =
        const { RefCell::new(None) };
}

pub(super) fn start_datatable_resize(
    spec: ColResizeSpec,
    on_width: impl Fn(usize, f32, &mut Window, &mut App) + 'static,
) {
    ACTIVE_DATATABLE_RESIZE.with(|c| {
        *c.borrow_mut() = Some(ActiveColResize {
            window: spec.window,
            col_idx: spec.col_idx,
            start_x: spec.start_x,
            start_w: spec.start_w,
            min_w: spec.min_w,
            max_w: spec.max_w,
            on_width: Rc::new(on_width),
        });
    });
}

/// Root window mouse-move hook enabling smooth drag resizing on [`FluentDataTable`](super::FluentDataTable) columns.
pub fn handle_datatable_resize_move(
    ev: &MouseMoveEvent,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let maybe = ACTIVE_DATATABLE_RESIZE.with(|c| {
        c.borrow().as_ref().map(|r| {
            (
                r.window,
                r.col_idx,
                r.start_x,
                r.start_w,
                r.min_w,
                r.max_w,
                Rc::clone(&r.on_width),
            )
        })
    });
    let Some((win_handle, col_idx, start_x, start_w, min_w, max_w, on_width)) = maybe else {
        return false;
    };
    if win_handle.window_id() != window.window_handle().window_id() {
        return false;
    }
    if ev.pressed_button != Some(MouseButton::Left) {
        ACTIVE_DATATABLE_RESIZE.with(|c| *c.borrow_mut() = None);
        return false;
    }
    let next_w = (start_w + (f32::from(ev.position.x) - start_x)).clamp(min_w, max_w);
    window.defer(cx, move |win, cx| {
        on_width(col_idx, next_w, win, cx);
        win.refresh();
    });
    true
}

/// Ends any active [`FluentDataTable`](super::FluentDataTable) column resize drag on mouse release.
pub fn end_datatable_resize() -> bool {
    ACTIVE_DATATABLE_RESIZE.with(|c| c.borrow_mut().take().is_some())
}
