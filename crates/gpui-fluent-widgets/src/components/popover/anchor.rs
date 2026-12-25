use gpui::*;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::Arc;

/// Anchor placement relative to a popover's trigger element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PopoverPlacement {
    #[default]
    BottomStart,
    Bottom,
    BottomEnd,
    TopStart,
    Top,
    TopEnd,
    RightStart,
    Right,
    RightEnd,
    LeftStart,
    Left,
    LeftEnd,
}

/// Shared registry storing the last painted parent-window bounds of named popup trigger elements.
///
/// Wrap triggers with [`popover_anchor`] so [`PopupWindowManager`](super::PopupWindowManager) can
/// position popup windows directly beside the trigger without clipping inside cards or scroll
/// containers.
#[derive(Clone, Default)]
pub struct PopupAnchorRegistry {
    anchors: Arc<Mutex<HashMap<String, Bounds<Pixels>>>>,
}

impl PopupAnchorRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&self, key: &str, bounds: Bounds<Pixels>) {
        self.anchors.lock().insert(key.to_string(), bounds);
    }

    pub fn get(&self, key: &str) -> Option<Bounds<Pixels>> {
        self.anchors.lock().get(key).copied()
    }
}

/// Layout-transparent wrapper element returned by [`popover_anchor`] that records the exact
/// painted `Bounds<Pixels>` of its inner trigger without introducing an extra stretching wrapper.
pub struct PopoverAnchor {
    registry: PopupAnchorRegistry,
    key: String,
    child: AnyElement,
}

impl Element for PopoverAnchor {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let layout_id = self.child.request_layout(window, cx);
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.registry.record(&self.key, bounds);
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

/// Wraps a trigger element and continuously records its exact painted bounds in `registry` under
/// `key`, without altering flex sizing or stretching fixed-width triggers.
pub fn popover_anchor(
    registry: &PopupAnchorRegistry,
    key: impl Into<String>,
    trigger: impl IntoElement,
) -> PopoverAnchor {
    PopoverAnchor {
        registry: registry.clone(),
        key: key.into(),
        child: trigger.into_any_element(),
    }
}

/// Renders a trigger element in normal flow and, when `open` is `true`, floats `panel` directly
/// beside it in GPUI's deferred overlay layer (`priority = 20`).
pub fn anchored_popover(
    trigger: impl IntoElement,
    open: bool,
    placement: PopoverPlacement,
    gap_px: f32,
    panel: impl IntoElement,
) -> Div {
    let mut wrap = div().relative().child(trigger);
    if open {
        let mut floating =
            div()
                .absolute()
                .occlude()
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                });
        floating = match placement {
            PopoverPlacement::BottomStart | PopoverPlacement::Bottom => {
                floating.top(relative(1.0)).left_0().mt(px(gap_px))
            }
            PopoverPlacement::BottomEnd => floating.top(relative(1.0)).right_0().mt(px(gap_px)),
            PopoverPlacement::TopStart | PopoverPlacement::Top => {
                floating.bottom(relative(1.0)).left_0().mb(px(gap_px))
            }
            PopoverPlacement::TopEnd => floating.bottom(relative(1.0)).right_0().mb(px(gap_px)),
            PopoverPlacement::RightStart | PopoverPlacement::Right | PopoverPlacement::RightEnd => {
                floating.left(relative(1.0)).top_0().ml(px(gap_px))
            }
            PopoverPlacement::LeftStart | PopoverPlacement::Left | PopoverPlacement::LeftEnd => {
                floating.right(relative(1.0)).top_0().mr(px(gap_px))
            }
        };
        wrap = wrap
            .child(deferred(floating.shadow_lg().rounded(px(8.0)).child(panel)).with_priority(20));
    }
    wrap
}

/// Root-level transparent click-outside catcher (`priority = 15`) paired with `anchored_popover`.
pub fn popover_backdrop(
    id: impl Into<ElementId>,
    on_dismiss: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> Deferred {
    deferred(
        div()
            .id(id)
            .absolute()
            .inset_0()
            .on_mouse_down(MouseButton::Left, on_dismiss),
    )
    .with_priority(15)
}
