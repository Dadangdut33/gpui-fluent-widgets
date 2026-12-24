use super::scrollbar::fluent_v_scrollbar;
use crate::common::theme::FluentTheme;
use gpui::*;

/// Theme spacing scale usable in [`Center`], [`Flex`], [`Group`], [`Stack`], and [`Space`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum SpacingSize {
    None,
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
    Px(f32),
}

impl SpacingSize {
    pub fn to_px(self) -> Pixels {
        px(match self {
            Self::None => 0.0,
            Self::Xs => 4.0,
            Self::Sm => 8.0,
            Self::Md => 12.0,
            Self::Lg => 16.0,
            Self::Xl => 24.0,
            Self::Px(v) => v.max(0.0),
        })
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "0",
            Self::Xs => "xs (4px)",
            Self::Sm => "sm (8px)",
            Self::Md => "md (12px)",
            Self::Lg => "lg (16px)",
            Self::Xl => "xl (24px)",
            Self::Px(_) => "custom",
        }
    }
}

/// Cross-axis alignment for [`Flex`], [`Group`], and [`Stack`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LayoutAlign {
    #[default]
    Stretch,
    Start,
    Center,
    End,
}

/// Main-axis justification for [`Flex`], [`Group`], and [`Stack`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LayoutJustify {
    #[default]
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

/// Wrapping mode for [`Flex`] and [`Group`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LayoutWrap {
    #[default]
    Wrap,
    NoWrap,
    WrapReverse,
}

/// Flex direction for [`Flex`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlexDir {
    #[default]
    Row,
    Column,
    RowReverse,
    ColumnReverse,
}

fn apply_align(d: Div, align: LayoutAlign) -> Div {
    match align {
        LayoutAlign::Stretch => d.items_stretch(),
        LayoutAlign::Start => d.items_start(),
        LayoutAlign::Center => d.items_center(),
        LayoutAlign::End => d.items_end(),
    }
}

fn apply_justify(d: Div, justify: LayoutJustify) -> Div {
    match justify {
        LayoutJustify::Start => d.justify_start(),
        LayoutJustify::Center => d.justify_center(),
        LayoutJustify::End => d.justify_end(),
        LayoutJustify::SpaceBetween => d.justify_between(),
        LayoutJustify::SpaceAround => d.justify_around(),
        LayoutJustify::SpaceEvenly => d.justify_evenly(),
    }
}

fn apply_wrap(d: Div, wrap: LayoutWrap) -> Div {
    match wrap {
        LayoutWrap::Wrap => d.flex_wrap(),
        LayoutWrap::NoWrap => d.flex_nowrap(),
        LayoutWrap::WrapReverse => d.flex_wrap_reverse(),
    }
}

/// Centering container (`Center`) aligning child content horizontally and vertically.
pub struct Center {
    inline: bool,
    width: Option<Pixels>,
    height: Option<Pixels>,
    child: Option<AnyElement>,
}

impl Default for Center {
    fn default() -> Self {
        Self::new()
    }
}

impl Center {
    pub fn new() -> Self {
        Self {
            inline: false,
            width: None,
            height: None,
            child: None,
        }
    }

    pub fn inline(mut self, inline: bool) -> Self {
        self.inline = inline;
        self
    }

    pub fn w(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    pub fn h(mut self, height: Pixels) -> Self {
        self.height = Some(height);
        self
    }

    pub fn child(mut self, el: impl IntoElement) -> Self {
        self.child = Some(el.into_any_element());
        self
    }

    pub fn build(self) -> Div {
        let mut d = div().flex().items_center().justify_center();
        if !self.inline && self.width.is_none() {
            d = d.w_full();
        }
        if let Some(w) = self.width {
            d = d.w(w);
        }
        if let Some(h) = self.height {
            d = d.h(h);
        }
        if let Some(c) = self.child {
            d = d.child(c);
        }
        d
    }
}

/// Shorthand for [`Center`].
pub fn center(child: impl IntoElement) -> Div {
    Center::new().child(child).build()
}

/// Spacing utility (`Space`) adding explicit horizontal (`w`) or vertical (`h`) spacing.
pub struct Space {
    width: SpacingSize,
    height: SpacingSize,
}

impl Default for Space {
    fn default() -> Self {
        Self::new()
    }
}

impl Space {
    pub fn new() -> Self {
        Self {
            width: SpacingSize::None,
            height: SpacingSize::None,
        }
    }

    pub fn w(mut self, w: SpacingSize) -> Self {
        self.width = w;
        self
    }

    pub fn h(mut self, h: SpacingSize) -> Self {
        self.height = h;
        self
    }

    pub fn build(self) -> Div {
        div()
            .flex_shrink_0()
            .w(self.width.to_px())
            .h(self.height.to_px())
    }
}

/// Horizontal spacer element (`<Space w={...} />`).
pub fn space_w(w: SpacingSize) -> Div {
    Space::new().w(w).build()
}

/// Vertical spacer element (`<Space h={...} />`).
pub fn space_h(h: SpacingSize) -> Div {
    Space::new().h(h).build()
}

/// Vertical flexbox layout (`Stack`) with consistent spacing and alignment.
pub struct Stack {
    gap: SpacingSize,
    align: LayoutAlign,
    justify: LayoutJustify,
    children: Vec<AnyElement>,
}

impl Default for Stack {
    fn default() -> Self {
        Self::new()
    }
}

impl Stack {
    pub fn new() -> Self {
        Self {
            gap: SpacingSize::Md,
            align: LayoutAlign::Stretch,
            justify: LayoutJustify::Start,
            children: Vec::new(),
        }
    }

    pub fn gap(mut self, gap: SpacingSize) -> Self {
        self.gap = gap;
        self
    }

    pub fn align(mut self, align: LayoutAlign) -> Self {
        self.align = align;
        self
    }

    pub fn justify(mut self, justify: LayoutJustify) -> Self {
        self.justify = justify;
        self
    }

    pub fn child(mut self, el: impl IntoElement) -> Self {
        self.children.push(el.into_any_element());
        self
    }

    pub fn children(mut self, els: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(els.into_iter().map(|e| e.into_any_element()));
        self
    }

    pub fn build(self) -> Div {
        let d = div().w_full().flex().flex_col().gap(self.gap.to_px());
        let d = apply_align(d, self.align);
        let d = apply_justify(d, self.justify);
        d.children(self.children)
    }
}

/// Shorthand constructor for [`Stack`].
pub fn stack() -> Stack {
    Stack::new()
}

/// Horizontal flex row (`Group`) with gap, justify, align, wrap, and equal-width `grow`.
pub struct Group {
    gap: SpacingSize,
    justify: LayoutJustify,
    align: LayoutAlign,
    wrap: LayoutWrap,
    grow: bool,
    prevent_grow_overflow: bool,
    children: Vec<AnyElement>,
}

impl Default for Group {
    fn default() -> Self {
        Self::new()
    }
}

impl Group {
    pub fn new() -> Self {
        Self {
            gap: SpacingSize::Md,
            justify: LayoutJustify::Start,
            align: LayoutAlign::Center,
            wrap: LayoutWrap::Wrap,
            grow: false,
            prevent_grow_overflow: true,
            children: Vec::new(),
        }
    }

    pub fn gap(mut self, gap: SpacingSize) -> Self {
        self.gap = gap;
        self
    }

    pub fn justify(mut self, justify: LayoutJustify) -> Self {
        self.justify = justify;
        self
    }

    pub fn align(mut self, align: LayoutAlign) -> Self {
        self.align = align;
        self
    }

    pub fn wrap(mut self, wrap: LayoutWrap) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn grow(mut self, grow: bool) -> Self {
        self.grow = grow;
        self
    }

    pub fn prevent_grow_overflow(mut self, prevent: bool) -> Self {
        self.prevent_grow_overflow = prevent;
        self
    }

    pub fn child(mut self, el: impl IntoElement) -> Self {
        self.children.push(el.into_any_element());
        self
    }

    pub fn children(mut self, els: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(els.into_iter().map(|e| e.into_any_element()));
        self
    }

    pub fn build(self) -> Div {
        let mut d = div().w_full().flex().flex_row().gap(self.gap.to_px());
        d = apply_align(d, self.align);
        d = apply_justify(d, self.justify);
        d = apply_wrap(d, self.wrap);
        if self.grow {
            for child in self.children {
                let mut slot = div().flex_1().flex().flex_col();
                if self.prevent_grow_overflow {
                    slot = slot.min_w(px(0.0)).overflow_hidden();
                }
                d = d.child(slot.child(child));
            }
            d
        } else {
            d.children(self.children)
        }
    }
}

/// Shorthand constructor for [`Group`].
pub fn group_layout() -> Group {
    Group::new()
}

/// General-purpose flexbox container (`Flex`) with full direction, wrap, gap, align, and justify control.
pub struct Flex {
    direction: FlexDir,
    wrap: LayoutWrap,
    justify: LayoutJustify,
    align: LayoutAlign,
    gap: Option<SpacingSize>,
    row_gap: Option<SpacingSize>,
    column_gap: Option<SpacingSize>,
    children: Vec<AnyElement>,
}

impl Default for Flex {
    fn default() -> Self {
        Self::new()
    }
}

impl Flex {
    pub fn new() -> Self {
        Self {
            direction: FlexDir::Row,
            wrap: LayoutWrap::Wrap,
            justify: LayoutJustify::Start,
            align: LayoutAlign::Start,
            gap: Some(SpacingSize::Md),
            row_gap: None,
            column_gap: None,
            children: Vec::new(),
        }
    }

    pub fn direction(mut self, dir: FlexDir) -> Self {
        self.direction = dir;
        self
    }

    pub fn wrap(mut self, wrap: LayoutWrap) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn justify(mut self, justify: LayoutJustify) -> Self {
        self.justify = justify;
        self
    }

    pub fn align(mut self, align: LayoutAlign) -> Self {
        self.align = align;
        self
    }

    pub fn gap(mut self, gap: SpacingSize) -> Self {
        self.gap = Some(gap);
        self
    }

    pub fn row_gap(mut self, gap: SpacingSize) -> Self {
        self.row_gap = Some(gap);
        self
    }

    pub fn column_gap(mut self, gap: SpacingSize) -> Self {
        self.column_gap = Some(gap);
        self
    }

    pub fn child(mut self, el: impl IntoElement) -> Self {
        self.children.push(el.into_any_element());
        self
    }

    pub fn children(mut self, els: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(els.into_iter().map(|e| e.into_any_element()));
        self
    }

    pub fn build(self) -> Div {
        let mut d = div().w_full().flex();
        d = match self.direction {
            FlexDir::Row => d.flex_row(),
            FlexDir::Column => d.flex_col(),
            FlexDir::RowReverse => d.flex_row_reverse(),
            FlexDir::ColumnReverse => d.flex_col_reverse(),
        };
        d = apply_wrap(d, self.wrap);
        d = apply_justify(d, self.justify);
        d = apply_align(d, self.align);
        if let Some(g) = self.gap {
            d = d.gap(g.to_px());
        }
        if let Some(rg) = self.row_gap {
            d = d.gap_y(rg.to_px());
        }
        if let Some(cg) = self.column_gap {
            d = d.gap_x(cg.to_px());
        }
        d.children(self.children)
    }
}

/// Shorthand constructor for [`Flex`].
pub fn flex_layout() -> Flex {
    Flex::new()
}

/// Subtle horizontal divider line (`HorizontalSeparator`).
pub fn fluent_divider(t: FluentTheme) -> Div {
    div().w_full().h(px(1.0)).bg(t.border_subtle)
}

pub fn horizontal_separator(t: FluentTheme) -> Div {
    fluent_divider(t)
}

/// Subtle vertical divider line (`VerticalSeparator`).
pub fn vertical_separator(t: FluentTheme) -> Div {
    div().w(px(1.0)).h_full().bg(t.border_subtle)
}

/// Wrapping horizontal layout (`FlowLayout` / `AdaptiveFlowLayout`).
pub fn flow_layout(gap_px: f32, children: Vec<AnyElement>) -> Div {
    div()
        .w_full()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(gap_px))
        .children(children)
}

/// Vertical stack helper (`VBoxLayout`).
pub fn v_box_layout(gap_px: f32, children: Vec<AnyElement>) -> Div {
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(gap_px))
        .children(children)
}

/// Horizontal row helper (`HBoxLayout`).
pub fn h_box_layout(gap_px: f32, children: Vec<AnyElement>) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(gap_px))
        .children(children)
}

/// Accordion-style expanding container helper (`ExpandLayout`).
pub fn expand_layout(gap_px: f32, children: Vec<AnyElement>) -> Div {
    v_box_layout(gap_px, children)
}

/// Scrollable area paired with a visible Fluent vertical scrollbar (`ScrollArea` / `SmoothScrollArea`).
///
/// Honors global [`FluentTheme::scroll`] smooth-scrolling settings and captures mouse-wheel events
/// when scrollable so nested scroll areas take priority over outer page scrolling.
pub fn scroll_area(
    t: FluentTheme,
    id: impl Into<ElementId>,
    handle: &ScrollHandle,
    content: impl IntoElement,
) -> Div {
    scroll_area_with_smooth(t, id, handle, None, content)
}

/// Scrollable area with an explicit per-component smooth-scroll override
/// (`None` inherits `t.scroll.smooth`, `Some(true)` forces smooth, `Some(false)` forces instant).
pub fn scroll_area_with_smooth(
    t: FluentTheme,
    id: impl Into<ElementId>,
    handle: &ScrollHandle,
    smooth_override: Option<bool>,
    content: impl IntoElement,
) -> Div {
    let elem_id = id.into();
    let scroll_key = format!("scroll-area-{elem_id:?}");
    let h_wheel = handle.clone();
    div()
        .relative()
        .size_full()
        .child(
            div()
                .id(elem_id)
                .track_scroll(handle)
                .size_full()
                .overflow_y_scroll()
                .pr(px(12.0))
                .on_scroll(move |ev, win, cx| {
                    super::scrollbar::handle_fluent_scroll_event(
                        &scroll_key,
                        &h_wheel,
                        ev,
                        win,
                        cx,
                        t,
                        smooth_override,
                        false,
                        true,
                    );
                })
                .child(content),
        )
        .child(fluent_v_scrollbar(t, handle))
}

/// Consistent Settings page header where the left title/subtitle column wraps gracefully
/// and never collides with right-aligned action buttons.
pub fn settings_page_header(
    t: FluentTheme,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    actions: impl IntoElement,
) -> Div {
    div()
        .w_full()
        .min_w(px(0.0))
        .flex()
        .items_start()
        .justify_between()
        .gap(px(16.0))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .max_w(px(560.0))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_base()
                        .font_weight(FontWeight::BOLD)
                        .text_color(t.text_primary)
                        .child(title.into()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(t.text_muted)
                        .child(subtitle.into()),
                ),
        )
        .child(div().flex_shrink_0().child(actions))
}
