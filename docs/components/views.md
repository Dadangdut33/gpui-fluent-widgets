# Views, Virtualized Lists & Pagers

`gpui_fluent_widgets::components::views` and `columns`

For full-featured enterprise tables with caching, sorting, filtering, pagination, inline editing, and CSV/JSON export, see **[DataTable](data_table.md)**.

## Exports

- **Virtualized Lists:** `ListItem`, `scrollable_virtualized_list`, `scrollable_virtualized_list_with_smooth` (GPUI native `uniform_list` with Fluent scrollbar, smooth scroll override, and browser-style scroll chaining), `list_view`, `virtualized_list_view`
- **Trees:** `TreeNode`, `tree_view`, `tree_view_checkable`
- **Simple Tables & Pagination:** `SortDirection`, `simple_table_view`, `sortable_table_view`, `fluent_pagination_bar`, `Columns`, `Table`
- **Carousels & Pagers:** `flip_view`, `vertical_flip_view`, `pips_pager`, `vertical_pips_pager`

## Usage

```rust
scrollable_virtualized_list_with_smooth(
    t,
    "files-vlist",
    self.items.clone(),         // Arc<[ListItem]>
    &self.vlist_handle,
    240.0,
    self.selected.clone(),
    None,                       // None = inherit t.scroll.smooth, Some(bool) = override
    on_select,
)
```
