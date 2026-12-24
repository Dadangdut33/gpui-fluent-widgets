//! Full-featured, production-grade Data Table (`FluentDataTable`) for GPUI.
//!
//! Capabilities:
//! - Multi-column sorting (click to cycle Asc/Desc/None, Shift+Click for multi-sort priorities)
//! - Global quick search + toggleable per-column filter row (text & facet cycles)
//! - Interactive drag-to-resize columns (with double-click width reset)
//! - Column Manager (show/hide columns, reorder left/right, pin left/none/right, reset layout)
//! - Row selection (`None` / `Single` / `Multiple`), tri-state Select All, Shift+Click range select, bulk actions bar
//! - Expandable detail sub-rows (per-row toggle + expand/collapse all)
//! - Inline cell editing (double-click editable cell -> Enter commits, Esc cancels)
//! - Dynamic row grouping with collapsible group headers and group counts/totals
//! - Sticky aggregation footer row (`Count`, `Sum`, `Avg`, `Min`, `Max`)
//! - Dual rendering modes: Paginated (`10/25/50/100`) OR native GPUI `uniform_list` Virtualized scrolling (5,000+ rows)
//! - Density (`Compact` / `Standard` / `Comfortable`), zebra stripes, borders, loading overlay, CSV/JSON export, keyboard navigation

mod body;
mod export;
mod footer;
mod header;
mod query;
mod render;
mod resize;
mod row;
mod state;
mod toolbar;
mod types;

pub use resize::*;
pub use state::*;
pub use types::*;
