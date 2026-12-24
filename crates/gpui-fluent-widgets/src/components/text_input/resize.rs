use gpui::*;
use std::cell::RefCell;
use std::rc::Rc;

type ResizeHeightCb = Rc<dyn Fn(f32, &mut Window, &mut App)>;

struct ActiveTextboxResize {
    window: AnyWindowHandle,
    start_y: f32,
    start_height: f32,
    min_height: f32,
    max_height: f32,
    on_height: ResizeHeightCb,
}

thread_local! {
    static ACTIVE_TEXTBOX_RESIZE: RefCell<Option<ActiveTextboxResize>> =
        const { RefCell::new(None) };
}

pub(super) fn start_textbox_resize(
    window: AnyWindowHandle,
    start_y: f32,
    start_height: f32,
    min_height: f32,
    max_height: f32,
    on_height: impl Fn(f32, &mut Window, &mut App) + 'static,
) {
    ACTIVE_TEXTBOX_RESIZE.with(|c| {
        *c.borrow_mut() = Some(ActiveTextboxResize {
            window,
            start_y,
            start_height,
            min_height,
            max_height,
            on_height: Rc::new(on_height),
        });
    });
}

/// Root window mouse-move hook enabling smooth drag-to-resize on resizable multiline textboxes
/// even when the cursor drifts outside the resize grip.
pub fn handle_textbox_resize_move(ev: &MouseMoveEvent, window: &mut Window, cx: &mut App) -> bool {
    let maybe = ACTIVE_TEXTBOX_RESIZE.with(|c| {
        let borrow = c.borrow();
        borrow.as_ref().map(|r| {
            (
                r.window,
                r.start_y,
                r.start_height,
                r.min_height,
                r.max_height,
                Rc::clone(&r.on_height),
            )
        })
    });
    let Some((win_handle, start_y, start_h, min_h, max_h, on_h)) = maybe else {
        return false;
    };
    if win_handle.window_id() != window.window_handle().window_id() {
        return false;
    }
    if ev.pressed_button != Some(MouseButton::Left) {
        ACTIVE_TEXTBOX_RESIZE.with(|c| *c.borrow_mut() = None);
        return false;
    }
    let dy = f32::from(ev.position.y) - start_y;
    let next_h = (start_h + dy).clamp(min_h, max_h);
    window.defer(cx, move |win, cx| {
        on_h(next_h, win, cx);
        win.refresh();
    });
    true
}

/// Ends any active multiline textbox vertical resize drag on mouse release.
pub fn end_textbox_resize() -> bool {
    ACTIVE_TEXTBOX_RESIZE.with(|c| c.borrow_mut().take().is_some())
}
