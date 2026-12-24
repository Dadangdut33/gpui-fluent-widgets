use super::types::{
    DataColumnPin, DataSelectionMode, DataTableColumn, DataTableEvent, DataTableRow, DisplayEntry,
    TableDensity,
};
use crate::common::theme::FluentTheme;
use crate::components::text_input::{FluentTextInput, TextInputEvent};
use crate::components::views::SortDirection;
use gpui::*;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Full-featured, interactive GPUI Data Table entity.
pub struct FluentDataTable {
    pub(super) theme: FluentTheme,
    pub(super) columns: Vec<DataTableColumn>,
    pub(super) column_order: Vec<usize>,
    pub(super) hidden_columns: HashSet<String>,
    pub(super) rows: Vec<DataTableRow>,

    // Search & filtering
    pub(super) search_input: Entity<FluentTextInput>,
    pub(super) global_query: String,
    pub(super) show_column_filters: bool,
    pub(super) column_filters: HashMap<usize, String>,
    pub(super) filter_inputs: HashMap<usize, Entity<FluentTextInput>>,

    // Sorting
    pub(super) sorts: Vec<(usize, SortDirection)>,

    // Grouping
    pub(super) group_by_col: Option<usize>,
    pub(super) collapsed_groups: HashSet<String>,

    // Selection & expansion
    pub selection_mode: DataSelectionMode,
    pub(super) selected_ids: HashSet<String>,
    pub(super) last_selected_pos: Option<usize>,
    pub expandable: bool,
    pub(super) expanded_ids: HashSet<String>,
    pub(super) focused_row_id: Option<String>,

    // Inline editing
    pub(super) editing_cell: Option<(String, usize)>,
    pub(super) cell_editor: Entity<FluentTextInput>,

    // Pagination & Virtualization
    pub virtualized: bool,
    pub page: usize,
    pub page_size: usize,
    pub(super) vlist_handle: UniformListScrollHandle,
    pub(super) v_scroll: ScrollHandle,
    pub(super) h_scroll: ScrollHandle,
    pub show_scrollbar_x: bool,
    pub show_scrollbar_y: bool,
    /// Optional per-table smooth scrolling override (`None` inherits `self.theme.scroll.smooth`).
    pub smooth_scroll: Option<bool>,
    pub body_height_px: f32,

    // Cached query/sort/group/aggregation results (O(1) steady-frame renders for 5,000+ rows)
    pub(super) row_id_lower: Vec<String>,
    pub(super) row_cells_lower: Vec<Vec<String>>,
    pub(super) cache_dirty: bool,
    pub(super) cached_filtered: Arc<Vec<usize>>,
    pub(super) cached_entries: Arc<Vec<DisplayEntry>>,
    pub(super) cached_aggs: HashMap<usize, String>,

    // Visual & layout flags
    pub density: TableDensity,
    pub striped: bool,
    pub with_row_borders: bool,
    pub with_column_borders: bool,
    pub highlight_on_hover: bool,
    pub show_toolbar: bool,
    pub show_footer: bool,
    pub show_row_actions: bool,
    pub loading: bool,
    pub(super) columns_panel_open: bool,
    pub(super) next_clone_seq: usize,

    pub(super) focus_handle: FocusHandle,
    _subs: Vec<Subscription>,
}

impl EventEmitter<DataTableEvent> for FluentDataTable {}

impl Focusable for FluentDataTable {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl FluentDataTable {
    pub fn new(
        theme: FluentTheme,
        columns: Vec<DataTableColumn>,
        rows: Vec<DataTableRow>,
        cx: &mut Context<Self>,
    ) -> Self {
        let search_input = cx.new(|cx| {
            FluentTextInput::new("", "Search all columns...", false, cx)
                .with_bare(true)
                .with_theme(theme)
        });
        let cell_editor = cx.new(|cx| {
            FluentTextInput::new("", "Edit value...", false, cx)
                .with_bare(true)
                .with_theme(theme)
        });

        let mut subs = Vec::new();
        subs.push(cx.subscribe(
            &search_input,
            |this, _, ev: &TextInputEvent, cx| {
                if let TextInputEvent::Changed(txt) = ev {
                    this.global_query = txt.clone();
                    this.page = 0;
                    this.cache_dirty = true;
                    cx.notify();
                }
            },
        ));
        subs.push(cx.subscribe(
            &cell_editor,
            |this, _, ev: &TextInputEvent, cx| {
                if let TextInputEvent::Submit(val) = ev {
                    this.commit_inline_edit(val.clone(), cx);
                }
            },
        ));

        let col_count = columns.len();
        let mut filter_inputs = HashMap::new();
        for (ci, col) in columns.iter().enumerate() {
            let ph = format!("Filter {}...", col.header);
            let fi = cx.new(|cx| {
                FluentTextInput::new("", ph, false, cx)
                    .with_bare(true)
                    .with_theme(theme)
            });
            subs.push(cx.subscribe(&fi, move |this, _, ev: &TextInputEvent, cx| {
                if let TextInputEvent::Changed(txt) = ev {
                    if txt.trim().is_empty() {
                        this.column_filters.remove(&ci);
                    } else {
                        this.column_filters.insert(ci, txt.clone());
                    }
                    this.page = 0;
                    this.cache_dirty = true;
                    cx.notify();
                }
            }));
            filter_inputs.insert(ci, fi);
        }

        let (row_id_lower, row_cells_lower) = Self::build_lower_cache(&rows);

        Self {
            theme,
            columns,
            column_order: (0..col_count).collect(),
            hidden_columns: HashSet::new(),
            rows,
            search_input,
            global_query: String::new(),
            show_column_filters: false,
            column_filters: HashMap::new(),
            filter_inputs,
            sorts: Vec::new(),
            group_by_col: None,
            collapsed_groups: HashSet::new(),
            selection_mode: DataSelectionMode::Multiple,
            selected_ids: HashSet::new(),
            last_selected_pos: None,
            expandable: true,
            expanded_ids: HashSet::new(),
            focused_row_id: None,
            editing_cell: None,
            cell_editor,
            virtualized: false,
            page: 0,
            page_size: 10,
            vlist_handle: UniformListScrollHandle::new(),
            v_scroll: ScrollHandle::new(),
            h_scroll: ScrollHandle::new(),
            show_scrollbar_x: true,
            show_scrollbar_y: true,
            smooth_scroll: None,
            body_height_px: 380.0,
            row_id_lower,
            row_cells_lower,
            cache_dirty: true,
            cached_filtered: Arc::new(Vec::new()),
            cached_entries: Arc::new(Vec::new()),
            cached_aggs: HashMap::new(),
            density: TableDensity::Standard,
            striped: true,
            with_row_borders: true,
            with_column_borders: false,
            highlight_on_hover: true,
            show_toolbar: true,
            show_footer: true,
            show_row_actions: true,
            loading: false,
            columns_panel_open: false,
            next_clone_seq: 1,
            focus_handle: cx.focus_handle(),
            _subs: subs,
        }
    }

    pub fn set_show_scrollbars(&mut self, x: bool, y: bool, cx: &mut Context<Self>) {
        if self.show_scrollbar_x != x || self.show_scrollbar_y != y {
            self.show_scrollbar_x = x;
            self.show_scrollbar_y = y;
            cx.notify();
        }
    }

    pub fn set_smooth_scroll(&mut self, smooth: Option<bool>, cx: &mut Context<Self>) {
        if self.smooth_scroll != smooth {
            self.smooth_scroll = smooth;
            cx.notify();
        }
    }

    pub fn set_theme(&mut self, theme: FluentTheme, cx: &mut Context<Self>) {
        self.theme = theme;
        self.search_input.update(cx, |i, cx| i.set_theme(theme, cx));
        self.cell_editor.update(cx, |i, cx| i.set_theme(theme, cx));
        for fi in self.filter_inputs.values() {
            fi.update(cx, |i, cx| i.set_theme(theme, cx));
        }
        cx.notify();
    }

    pub fn set_rows(&mut self, rows: Vec<DataTableRow>, cx: &mut Context<Self>) {
        self.rows = rows;
        self.selected_ids.clear();
        self.expanded_ids.clear();
        self.editing_cell = None;
        self.page = 0;
        self.rebuild_row_search_cache();
        cx.notify();
    }

    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    pub fn selected_ids(&self) -> Vec<String> {
        self.rows
            .iter()
            .filter(|r| self.selected_ids.contains(&r.id))
            .map(|r| r.id.clone())
            .collect()
    }

    pub fn set_group_by(&mut self, col_idx: Option<usize>, cx: &mut Context<Self>) {
        self.group_by_col = col_idx;
        self.collapsed_groups.clear();
        self.page = 0;
        self.cache_dirty = true;
        cx.notify();
    }

    pub fn set_column_width(&mut self, col_idx: usize, width: f32, cx: &mut Context<Self>) {
        if let Some(col) = self.columns.get_mut(col_idx) {
            col.width_px = width.clamp(col.min_width_px, col.max_width_px);
            cx.notify();
        }
    }

    pub fn reset_layout(&mut self, cx: &mut Context<Self>) {
        self.column_order = (0..self.columns.len()).collect();
        self.hidden_columns.clear();
        for c in &mut self.columns {
            c.width_px = c.default_width_px;
            c.pin = DataColumnPin::None;
        }
        self.sorts.clear();
        self.group_by_col = None;
        self.collapsed_groups.clear();
        self.cache_dirty = true;
        cx.notify();
    }

    pub fn clear_filters(&mut self, cx: &mut Context<Self>) {
        self.global_query.clear();
        self.column_filters.clear();
        self.search_input.update(cx, |i, cx| i.set_value("", cx));
        for fi in self.filter_inputs.values() {
            fi.update(cx, |i, cx| i.set_value("", cx));
        }
        self.page = 0;
        self.cache_dirty = true;
        cx.notify();
    }

    pub(super) fn toggle_sort(&mut self, col_idx: usize, multi: bool, cx: &mut Context<Self>) {
        if !self.columns.get(col_idx).is_some_and(|c| c.sortable) {
            return;
        }
        if multi {
            if let Some(pos) = self.sorts.iter().position(|&(c, _)| c == col_idx) {
                match self.sorts[pos].1 {
                    SortDirection::Asc => self.sorts[pos].1 = SortDirection::Desc,
                    SortDirection::Desc => {
                        self.sorts.remove(pos);
                    }
                }
            } else {
                self.sorts.push((col_idx, SortDirection::Asc));
            }
        } else {
            let cur = self
                .sorts
                .iter()
                .find(|&&(c, _)| c == col_idx)
                .map(|&(_, d)| d);
            self.sorts.clear();
            match cur {
                None => self.sorts.push((col_idx, SortDirection::Asc)),
                Some(SortDirection::Asc) => self.sorts.push((col_idx, SortDirection::Desc)),
                Some(SortDirection::Desc) => {}
            }
        }
        self.page = 0;
        self.cache_dirty = true;
        cx.notify();
    }

    pub(super) fn toggle_row_selection(
        &mut self,
        visible_pos: usize,
        visible_rows: &[usize],
        shift: bool,
        cx: &mut Context<Self>,
    ) {
        if self.selection_mode == DataSelectionMode::None {
            return;
        }
        let Some(&row_idx) = visible_rows.get(visible_pos) else {
            return;
        };
        if self.rows[row_idx].disabled {
            return;
        }
        let id = self.rows[row_idx].id.clone();

        match self.selection_mode {
            DataSelectionMode::None => {}
            DataSelectionMode::Single => {
                if self.selected_ids.contains(&id) {
                    self.selected_ids.clear();
                } else {
                    self.selected_ids.clear();
                    self.selected_ids.insert(id);
                }
                self.last_selected_pos = Some(visible_pos);
            }
            DataSelectionMode::Multiple => {
                if shift && let Some(anchor) = self.last_selected_pos {
                    let lo = anchor.min(visible_pos);
                    let hi = anchor.max(visible_pos);
                    for &ri in &visible_rows[lo..=hi] {
                        if !self.rows[ri].disabled {
                            self.selected_ids.insert(self.rows[ri].id.clone());
                        }
                    }
                } else {
                    if !self.selected_ids.remove(&id) {
                        self.selected_ids.insert(id);
                    }
                    self.last_selected_pos = Some(visible_pos);
                }
            }
        }
        cx.emit(DataTableEvent::SelectionChanged(self.selected_ids()));
        cx.notify();
    }

    pub(super) fn start_inline_edit(
        &mut self,
        row_id: String,
        col_idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.columns.get(col_idx).is_some_and(|c| c.editable) {
            return;
        }
        let cur_val = self
            .rows
            .iter()
            .find(|r| r.id == row_id)
            .and_then(|r| r.cells.get(col_idx))
            .cloned()
            .unwrap_or_default();
        self.editing_cell = Some((row_id, col_idx));
        self.cell_editor
            .update(cx, |inp, cx| inp.set_value(cur_val, cx));
        let fh = self.cell_editor.focus_handle(cx);
        window.focus(&fh, cx);
        cx.notify();
    }

    pub(super) fn commit_inline_edit(&mut self, value: String, cx: &mut Context<Self>) {
        if let Some((row_id, col_idx)) = self.editing_cell.take() {
            let col_id = self
                .columns
                .get(col_idx)
                .map(|c| c.id.clone())
                .unwrap_or_default();
            if let Some((ri, row)) = self
                .rows
                .iter_mut()
                .enumerate()
                .find(|(_, r)| r.id == row_id)
                && let Some(cell) = row.cells.get_mut(col_idx)
            {
                *cell = value.clone();
                if let Some(cell_l) = self
                    .row_cells_lower
                    .get_mut(ri)
                    .and_then(|v| v.get_mut(col_idx))
                {
                    *cell_l = value.to_lowercase();
                }
                self.cache_dirty = true;
            }
            cx.emit(DataTableEvent::CellEdited {
                row_id,
                col_id,
                new_value: value,
            });
            cx.notify();
        }
    }

    pub(super) fn handle_key_down(
        &mut self,
        ev: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.editing_cell.is_some() {
            if ev.keystroke.key == "escape" {
                self.editing_cell = None;
                cx.stop_propagation();
                cx.notify();
            }
            return;
        }
        self.ensure_cache();
        let filtered = Arc::clone(&self.cached_filtered);
        if filtered.is_empty() {
            return;
        }
        let cur_pos = self
            .focused_row_id
            .as_deref()
            .and_then(|id| filtered.iter().position(|&ri| self.rows[ri].id == id))
            .unwrap_or(0);

        match ev.keystroke.key.as_str() {
            "down" => {
                let next = (cur_pos + 1).min(filtered.len() - 1);
                self.focused_row_id = Some(self.rows[filtered[next]].id.clone());
                cx.stop_propagation();
                cx.notify();
            }
            "up" => {
                let next = cur_pos.saturating_sub(1);
                self.focused_row_id = Some(self.rows[filtered[next]].id.clone());
                cx.stop_propagation();
                cx.notify();
            }
            "space" => {
                self.toggle_row_selection(cur_pos, &filtered, ev.keystroke.modifiers.shift, cx);
                cx.stop_propagation();
            }
            "enter" if self.expandable => {
                let id = self.rows[filtered[cur_pos]].id.clone();
                if !self.expanded_ids.remove(&id) {
                    self.expanded_ids.insert(id);
                }
                cx.stop_propagation();
                cx.notify();
            }
            _ => {}
        }
    }
}
