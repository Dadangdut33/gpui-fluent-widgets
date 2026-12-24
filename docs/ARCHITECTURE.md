# Architecture — `gpui-fluent-widgets`

Modern Rust 2024 module layout (`foo.rs` + `foo/*.rs`, zero `mod.rs`) built cleanly on **GPUI `0.3.0`** with zero application-specific dependencies. Every production source file across both the library and interactive demo is kept focused and under 800 lines.

## Workspace Layout

### Library (`crates/gpui-fluent-widgets/src/`)

- `lib.rs` — crate entry point exporting `common::*`, `components::*`, and versioning helpers (`VERSION`, `LibraryVersion`, `version()`, `version_info()`).
- `prelude.rs` — single-import convenience (`use gpui_fluent_widgets::prelude::*;`).
- `common.rs` + `common/` — shared design tokens, theme & backdrop config (`theme.rs`, `skin.rs`, `color.rs`), fonts & Lucide SVG assets (`font.rs`, `icons.rs`), integrated motion & `MaxFps` (`anim.rs`), smooth scroll config (`smooth_scroll.rs`), routing, i18n, and tooltip/image utilities.
- `components.rs` + `components/` — cohesive single-file modules for focused widget families (`buttons.rs`, `selection.rs`, `labels.rs`, `layout.rs`, `grid.rs`, `splitter.rs`, `slider.rs`, `scrollbar.rs`, `overlays.rs`, `window.rs`, `navigation_rail.rs`, `menus.rs`, `settings.rs`, `pickers.rs`, `pin_input.rs`, `media.rs`, `cards.rs`, `columns.rs`, `combo_box.rs`, `line_edit_variants.rs`, `material.rs`, `meters.rs`, `setup_flow.rs`, `flags.rs`) plus folderized multi-part modules:
  - `code_view.rs` + `code_view/{input,render,syntax}.rs` + `code_view/syntax/{scan,rust,python,c_family,data_formats,web_markup,sql_shell,custom}.rs`
  - `combobox_kit.rs` + `combobox_kit/{pill,dropdown,select,autocomplete,multi_select,tags,cascader,tree_select}.rs`
  - `data_table.rs` + `data_table/{types,resize,state,query,export,toolbar,header,row,body,footer,render}.rs`
  - `data_viz.rs` + `data_viz/{bar_line,radial,radar_scatter,chat,waveform}.rs`
  - `date_time.rs` + `date_time/{calendar,date_picker,time_picker}.rs`
  - `dialogs.rs` + `dialogs/{message_box,flyout,teaching_tip,color_dialog}.rs`
  - `gallery.rs` + `gallery/{card,grid,carousel,lightbox,interactive}.rs`
  - `navigation.rs` + `navigation/{pivot,tabs,breadcrumb,segmented,panel,steps,stacked}.rs`
  - `popover.rs` + `popover/{anchor,options,win32,window_host,manager}.rs`
  - `spin_box.rs` + `spin_box/{editing,render}.rs`
  - `status.rs` + `status/{info_bar,toast_host,progress,badge,state_tooltip}.rs`
  - `text_input.rs` + `text_input/{resize,editing,render}.rs`
  - `views.rs` + `views/{list,tree,carousel,table}.rs`

### Interactive Docs & Demo (`examples/demo/src/`)

- `main.rs` — minimal entry point (~35 lines) launching the GPUI application.
- `cli.rs` — CLI flag parser (`--page`, `--theme`, `--backdrop`).
- `routes.rs` — `DemoPage` and `ActivePopover` route/anchor definitions.
- `app.rs` + `app/{init,actions,sidebar,popups,popup_content,popup_content_menus,render}.rs` — `DemoApp` state, initialization, actions, navigation rail, floating popups, and frameless window shell.
- `doc_kit.rs` + `doc_kit/{types,controls,section}.rs` — reusable documentation layout, Fluent Properties inspector controls, and tabbed code/parameter/token panels.
- `pages.rs` + `pages/<category>.rs` + `pages/<category>/<component>.rs` — dedicated one-file-per-component documentation pages organized under `window_layout/`, `combobox/`, `inputs/`, `datetime_nav/`, `overlays_status/`, and `data_media/`.

## Design Rules

1. **Pure GPUI primitives:** Every component takes `FluentTheme` (no global mutable theme locks) and returns standard GPUI `Div` / `Stateful<Div>` or `Entity<T>`.
2. **Root-captured dragging:** Sliders, scrollbars, resizable textboxes, splitters, and DataTable columns register active drag state cleared on root `mouse_up` and advanced on root `mouse_move`.
3. **Reference callbacks for `cx.listener`:** Value callbacks pass `&T` so consumers wire `cx.listener(|this, val: &T, win, cx| ...)` directly without extra wrapper closures.
4. **Native desktop integration:** Frameless window chrome, Windows 11 Mica/Mica Alt/Acrylic (with clean DWM/SWCA transition resets), macOS Vibrancy, Linux blur, and auto-sizing floating popup windows (`PopupWindowManager`).
5. **Library-backed monochrome icons:** All 2,212 icons come from `lucide-static-svg` (`MIT AND ISC`) via `FluentAssets` (`icons/<name>.svg`).
6. **Modern Rust 2024 facades:** Keep modules focused (< 800 lines) with `foo.rs` + `foo/*.rs` instead of `mod.rs`, re-exporting public symbols from parent facades so consumer imports remain flat and stable.
