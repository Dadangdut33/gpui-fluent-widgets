# DataTable

`gpui_fluent_widgets::components::data_table`

![FluentDataTable](../screenshots/data-table.png)

## Exports

- `FluentDataTable` — self-contained GPUI Entity for enterprise tabular datasets
- `DataTableColumn`, `DataTableRow`, `DataTableEvent`
- `DataColumnKind`: `Text`, `Number`, `Currency`, `Badge`, `Progress`, `Boolean`
- `DataColumnAlign`: `Left`, `Center`, `Right`
- `DataColumnPin`: `None`, `Left`, `Right`
- `DataAggregation`: `Count`, `Sum`, `Avg`, `Min`, `Max`
- `DataSelectionMode`: `None`, `Single`, `Multiple`
- `TableDensity`: `Compact`, `Standard`, `Comfortable`
- `handle_datatable_resize_move`, `end_datatable_resize`

## Key Features

- **High-performance 5,000+ rows:** Pre-lowercased search indices and cached filter/sort/group/aggregation passes deliver O(1) steady-frame rendering in both numbered **Paginated** (`10 / 25 / 50 / 100`) and native `uniform_list` **Virtual Scroll** modes.
- **Natural scrolling:** Independent `show_scrollbar_x` / `show_scrollbar_y` toggles, per-table `smooth_scroll: Option<bool>`, browser-style scroll boundary pass-through, and **`Shift + Wheel`** horizontal scrolling that skips Y.
- **Full interactivity:** Single & `Shift+Click` multi-column sorting, global + per-column filtering, row grouping with subtotals, double-click inline cell editing, column resizing/reordering/pinning/visibility, expandable row details, bulk actions, CSV/JSON export, and integrated `LoadingOverlay`.

## Usage

```rust
let columns = vec![
    DataTableColumn::new("name", "Engineer", 175.0)
        .editable(true)
        .pin(DataColumnPin::Left)
        .aggregation(DataAggregation::Count),
    DataTableColumn::new("status", "Status", 110.0).kind(DataColumnKind::Badge),
    DataTableColumn::new("budget", "Budget", 110.0)
        .kind(DataColumnKind::Currency)
        .editable(true)
        .aggregation(DataAggregation::Sum),
];

let table = cx.new(|cx| {
    let mut dt = FluentDataTable::new(t, columns, rows, cx);
    dt.show_scrollbar_x = true;
    dt.show_scrollbar_y = true;
    dt.smooth_scroll = None; // Inherit `t.scroll.smooth` (or `Some(true/false)`)
    dt
});
```
