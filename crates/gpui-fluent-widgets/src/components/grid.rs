use crate::common::anim::fluent_fade_in;
use crate::common::theme::FluentTheme;
use gpui::*;

/// Responsive value resolving against a container/viewport width in logical pixels.
///
/// Default breakpoints:
/// - `sm`: `>= 576px`
/// - `md`: `>= 768px`
/// - `lg`: `>= 992px`
/// - `xl`: `>= 1200px`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResponsiveValue<T: Copy> {
    pub base: T,
    pub sm: Option<T>,
    pub md: Option<T>,
    pub lg: Option<T>,
    pub xl: Option<T>,
}

impl<T: Copy> ResponsiveValue<T> {
    pub const fn fixed(base: T) -> Self {
        Self {
            base,
            sm: None,
            md: None,
            lg: None,
            xl: None,
        }
    }

    pub const fn sm(mut self, val: T) -> Self {
        self.sm = Some(val);
        self
    }

    pub const fn md(mut self, val: T) -> Self {
        self.md = Some(val);
        self
    }

    pub const fn lg(mut self, val: T) -> Self {
        self.lg = Some(val);
        self
    }

    pub const fn xl(mut self, val: T) -> Self {
        self.xl = Some(val);
        self
    }

    /// Resolves the active breakpoint value for the given logical width (in pixels).
    pub fn resolve(self, width_px: f32) -> T {
        let mut out = self.base;
        if width_px >= 576.0
            && let Some(v) = self.sm
        {
            out = v;
        }
        if width_px >= 768.0
            && let Some(v) = self.md
        {
            out = v;
        }
        if width_px >= 992.0
            && let Some(v) = self.lg
        {
            out = v;
        }
        if width_px >= 1200.0
            && let Some(v) = self.xl
        {
            out = v;
        }
        out
    }
}

impl<T: Copy> From<T> for ResponsiveValue<T> {
    fn from(value: T) -> Self {
        Self::fixed(value)
    }
}

/// Equal-width responsive multi-column layout (`SimpleGrid`).
pub struct SimpleGrid {
    cols: ResponsiveValue<usize>,
    spacing: ResponsiveValue<f32>,
    vertical_spacing: Option<ResponsiveValue<f32>>,
    items: Vec<AnyElement>,
}

impl Default for SimpleGrid {
    fn default() -> Self {
        Self::new()
    }
}

impl SimpleGrid {
    pub fn new() -> Self {
        Self {
            cols: ResponsiveValue::fixed(1),
            spacing: ResponsiveValue::fixed(12.0),
            vertical_spacing: None,
            items: Vec::new(),
        }
    }

    pub fn cols(mut self, cols: impl Into<ResponsiveValue<usize>>) -> Self {
        self.cols = cols.into();
        self
    }

    pub fn spacing(mut self, spacing_px: impl Into<ResponsiveValue<f32>>) -> Self {
        self.spacing = spacing_px.into();
        self
    }

    pub fn vertical_spacing(mut self, spacing_px: impl Into<ResponsiveValue<f32>>) -> Self {
        self.vertical_spacing = Some(spacing_px.into());
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.items.push(child.into_any_element());
        self
    }

    pub fn children<I, E>(mut self, children: I) -> Self
    where
        I: IntoIterator<Item = E>,
        E: IntoElement,
    {
        self.items
            .extend(children.into_iter().map(IntoElement::into_any_element));
        self
    }

    /// Builds the GPUI layout `Div` resolved for `viewport_width_px` (defaults to `1024.0`).
    pub fn build(self, viewport_width_px: f32) -> Div {
        let cols = self.cols.resolve(viewport_width_px).max(1);
        let gap_x = self.spacing.resolve(viewport_width_px).max(0.0);
        let gap_y = self
            .vertical_spacing
            .map(|v| v.resolve(viewport_width_px))
            .unwrap_or(gap_x)
            .max(0.0);

        let mut outer = div().w_full().flex().flex_col().gap(px(gap_y));
        let mut iter = self.items.into_iter().peekable();
        while iter.peek().is_some() {
            let mut row = div().w_full().flex().items_stretch().gap(px(gap_x));
            for _ in 0..cols {
                if let Some(item) = iter.next() {
                    row = row.child(div().flex_1().min_w(px(0.0)).child(item));
                } else {
                    row = row.child(div().flex_1().min_w(px(0.0)));
                }
            }
            outer = outer.child(row);
        }
        outer
    }

    /// Builds the layout with integrated `FluentTheme` entrance animation.
    pub fn build_animated(
        self,
        t: FluentTheme,
        id: impl Into<ElementId>,
        viewport_width_px: f32,
    ) -> Div {
        div()
            .w_full()
            .child(fluent_fade_in(t.motion, id, 140.0, self.build(viewport_width_px)))
    }
}

/// Column span specification for `GridCol` (`Cols(4)`, `Auto`, `Content`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridSpan {
    /// Fixed number of columns out of `Grid::columns` (default 12).
    Cols(u16),
    /// Automatically shares remaining space in the row.
    Auto,
    /// Sizes to fit its content width.
    Content,
}

impl Default for GridSpan {
    fn default() -> Self {
        Self::Cols(12)
    }
}

impl From<u16> for GridSpan {
    fn from(cols: u16) -> Self {
        Self::Cols(cols)
    }
}

/// Cross-axis alignment for `Grid` and `GridCol::align_self`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GridAlign {
    #[default]
    Stretch,
    Start,
    Center,
    End,
}

/// Main-axis justification for `Grid`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GridJustify {
    #[default]
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
}

/// Single column item inside a 12-column [`Grid`].
pub struct GridCol {
    pub span: ResponsiveValue<GridSpan>,
    pub offset: ResponsiveValue<u16>,
    pub order: i32,
    pub align_self: Option<GridAlign>,
    pub content: AnyElement,
}

impl GridCol {
    pub fn new(content: impl IntoElement) -> Self {
        Self {
            span: ResponsiveValue::fixed(GridSpan::Cols(12)),
            offset: ResponsiveValue::fixed(0),
            order: 0,
            align_self: None,
            content: content.into_any_element(),
        }
    }

    pub fn span(mut self, span: impl Into<ResponsiveValue<GridSpan>>) -> Self {
        self.span = span.into();
        self
    }

    pub fn span_cols(mut self, cols: u16) -> Self {
        self.span = ResponsiveValue::fixed(GridSpan::Cols(cols));
        self
    }

    pub fn span_auto(mut self) -> Self {
        self.span = ResponsiveValue::fixed(GridSpan::Auto);
        self
    }

    pub fn span_content(mut self) -> Self {
        self.span = ResponsiveValue::fixed(GridSpan::Content);
        self
    }

    pub fn offset(mut self, offset: impl Into<ResponsiveValue<u16>>) -> Self {
        self.offset = offset.into();
        self
    }

    pub fn order(mut self, order: i32) -> Self {
        self.order = order;
        self
    }

    pub fn align_self(mut self, align: GridAlign) -> Self {
        self.align_self = Some(align);
        self
    }
}

/// Customizable 12-column responsive `Grid` supporting `span`, `offset`,
/// `gutter`, `grow`, `align`, `justify`, `auto`, `content`, and `order`.
pub struct Grid {
    columns: u16,
    gutter_x: ResponsiveValue<f32>,
    gutter_y: Option<ResponsiveValue<f32>>,
    grow: bool,
    align: GridAlign,
    justify: GridJustify,
    cols: Vec<GridCol>,
}

impl Default for Grid {
    fn default() -> Self {
        Self::new()
    }
}

impl Grid {
    pub fn new() -> Self {
        Self {
            columns: 12,
            gutter_x: ResponsiveValue::fixed(12.0),
            gutter_y: None,
            grow: false,
            align: GridAlign::Stretch,
            justify: GridJustify::Start,
            cols: Vec::new(),
        }
    }

    pub fn columns(mut self, columns: u16) -> Self {
        self.columns = columns.max(1);
        self
    }

    pub fn gutter(mut self, gutter_px: impl Into<ResponsiveValue<f32>>) -> Self {
        self.gutter_x = gutter_px.into();
        self
    }

    pub fn gutter_y(mut self, gutter_px: impl Into<ResponsiveValue<f32>>) -> Self {
        self.gutter_y = Some(gutter_px.into());
        self
    }

    pub fn grow(mut self, grow: bool) -> Self {
        self.grow = grow;
        self
    }

    pub fn align(mut self, align: GridAlign) -> Self {
        self.align = align;
        self
    }

    pub fn justify(mut self, justify: GridJustify) -> Self {
        self.justify = justify;
        self
    }

    pub fn col(mut self, col: GridCol) -> Self {
        self.cols.push(col);
        self
    }

    pub fn cols(mut self, cols: impl IntoIterator<Item = GridCol>) -> Self {
        self.cols.extend(cols);
        self
    }

    /// Builds the GPUI `Div` grid layout resolved for `viewport_width_px`.
    pub fn build(mut self, viewport_width_px: f32) -> Div {
        let total_cols = self.columns.max(1) as f32;
        let gx = self.gutter_x.resolve(viewport_width_px).max(0.0);
        let gy = self
            .gutter_y
            .map(|v| v.resolve(viewport_width_px))
            .unwrap_or(gx)
            .max(0.0);

        // Stable sort by explicit `order`.
        self.cols.sort_by_key(|c| c.order);

        struct ResolvedCol {
            span: GridSpan,
            offset: u16,
            align_self: Option<GridAlign>,
            content: AnyElement,
        }

        // Partition columns into wrapped rows whenever span + offset exceeds `columns`.
        let mut rows: Vec<Vec<ResolvedCol>> = Vec::new();
        let mut current_row: Vec<ResolvedCol> = Vec::new();
        let mut used_cols: u16 = 0;

        for col in self.cols {
            let span = col.span.resolve(viewport_width_px);
            let offset = col
                .offset
                .resolve(viewport_width_px)
                .min(self.columns.saturating_sub(1));
            let needed = match span {
                GridSpan::Cols(n) => n.clamp(1, self.columns) + offset,
                GridSpan::Auto | GridSpan::Content => 1 + offset,
            };
            if !current_row.is_empty() && used_cols + needed > self.columns {
                rows.push(current_row);
                current_row = Vec::new();
                used_cols = 0;
            }
            used_cols = (used_cols + needed).min(self.columns);
            current_row.push(ResolvedCol {
                span,
                offset,
                align_self: col.align_self,
                content: col.content,
            });
        }
        if !current_row.is_empty() {
            rows.push(current_row);
        }

        let half_gx = gx * 0.5;
        let mut container = div().w_full().flex().flex_col().gap(px(gy));

        for row_items in rows {
            let mut row_div = div()
                .w_full()
                .flex()
                .flex_row()
                .mx(px(-half_gx));
            row_div = match self.align {
                GridAlign::Stretch => row_div.items_stretch(),
                GridAlign::Start => row_div.items_start(),
                GridAlign::Center => row_div.items_center(),
                GridAlign::End => row_div.items_end(),
            };
            row_div = match self.justify {
                GridJustify::Start => row_div.justify_start(),
                GridJustify::Center => row_div.justify_center(),
                GridJustify::End => row_div.justify_end(),
                GridJustify::SpaceBetween => row_div.justify_between(),
                GridJustify::SpaceAround => row_div.justify_around(),
            };

            let has_auto = row_items.iter().any(|c| matches!(c.span, GridSpan::Auto));

            for item in row_items {
                if item.offset > 0 {
                    let off_frac = (item.offset as f32 / total_cols).clamp(0.0, 1.0);
                    row_div = row_div.child(div().w(relative(off_frac)).flex_shrink_0());
                }

                let mut cell = div().px(px(half_gx)).min_w(px(0.0));
                cell = match item.span {
                    GridSpan::Cols(n) => {
                        let frac = (n.clamp(1, self.columns) as f32 / total_cols).clamp(0.0, 1.0);
                        if self.grow && !has_auto {
                            cell.flex_grow(1.0).flex_basis(relative(frac))
                        } else {
                            cell.w(relative(frac)).flex_shrink_0()
                        }
                    }
                    GridSpan::Auto => cell.flex_1(),
                    GridSpan::Content => cell.flex_shrink_0(),
                };
                if let Some(a) = item.align_self {
                    cell = match a {
                        GridAlign::Stretch => cell.self_stretch(),
                        GridAlign::Start => cell.self_start(),
                        GridAlign::Center => cell.self_center(),
                        GridAlign::End => cell.self_end(),
                    };
                }
                row_div = row_div.child(cell.child(item.content));
            }
            container = container.child(row_div);
        }

        container
    }

    /// Builds the grid with integrated `FluentTheme` entrance animation.
    pub fn build_animated(
        self,
        t: FluentTheme,
        id: impl Into<ElementId>,
        viewport_width_px: f32,
    ) -> Div {
        div()
            .w_full()
            .child(fluent_fade_in(t.motion, id, 140.0, self.build(viewport_width_px)))
    }
}

/// Functional helper building a [`SimpleGrid`].
pub fn simple_grid(
    cols: impl Into<ResponsiveValue<usize>>,
    spacing_px: f32,
    viewport_width_px: f32,
    children: Vec<AnyElement>,
) -> Div {
    SimpleGrid::new()
        .cols(cols)
        .spacing(spacing_px)
        .children(children)
        .build(viewport_width_px)
}

/// Functional helper building a [`Grid`].
pub fn fluent_grid(
    columns: u16,
    gutter_px: f32,
    grow: bool,
    viewport_width_px: f32,
    cols: Vec<GridCol>,
) -> Div {
    Grid::new()
        .columns(columns)
        .gutter(gutter_px)
        .grow(grow)
        .cols(cols)
        .build(viewport_width_px)
}
