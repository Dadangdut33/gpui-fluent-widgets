use super::state::FluentDataTable;
use super::types::{
    DataAggregation, DataColumnKind, DataColumnPin, DataTableRow, DisplayEntry, parse_numeric,
};
use crate::components::views::SortDirection;
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

impl FluentDataTable {
    pub(super) fn build_lower_cache(rows: &[DataTableRow]) -> (Vec<String>, Vec<Vec<String>>) {
        let mut ids = Vec::with_capacity(rows.len());
        let mut cells = Vec::with_capacity(rows.len());
        for r in rows {
            ids.push(r.id.to_lowercase());
            cells.push(r.cells.iter().map(|c| c.to_lowercase()).collect());
        }
        (ids, cells)
    }

    pub(super) fn rebuild_row_search_cache(&mut self) {
        let (ids, cells) = Self::build_lower_cache(&self.rows);
        self.row_id_lower = ids;
        self.row_cells_lower = cells;
        self.cache_dirty = true;
    }

    pub(super) fn ensure_cache(&mut self) {
        if !self.cache_dirty {
            return;
        }
        let filtered = self.filtered_and_sorted_indices();
        let entries = if self.group_by_col.is_some() {
            self.build_display_entries(&filtered)
        } else {
            Vec::new()
        };
        let mut aggs = HashMap::new();
        for ci in 0..self.columns.len() {
            if let Some(s) = self.compute_aggregation(ci, &filtered) {
                aggs.insert(ci, s);
            }
        }
        self.cached_filtered = Arc::new(filtered);
        self.cached_entries = Arc::new(entries);
        self.cached_aggs = aggs;
        self.cache_dirty = false;
    }

    pub(super) fn visible_column_indices(&self) -> Vec<usize> {
        let visible: Vec<usize> = self
            .column_order
            .iter()
            .copied()
            .filter(|&ci| {
                self.columns
                    .get(ci)
                    .is_some_and(|c| !self.hidden_columns.contains(&c.id))
            })
            .collect();
        let mut left = Vec::new();
        let mut center = Vec::new();
        let mut right = Vec::new();
        for ci in visible {
            match self.columns[ci].pin {
                DataColumnPin::Left => left.push(ci),
                DataColumnPin::None => center.push(ci),
                DataColumnPin::Right => right.push(ci),
            }
        }
        left.extend(center);
        left.extend(right);
        left
    }

    pub(super) fn filtered_and_sorted_indices(&self) -> Vec<usize> {
        let gq = self.global_query.trim().to_lowercase();
        let active_col_filters: Vec<(usize, String)> = self
            .column_filters
            .iter()
            .filter_map(|(&ci, fval)| {
                let fq = fval.trim().to_lowercase();
                (!fq.is_empty()).then_some((ci, fq))
            })
            .collect();

        let mut idxs: Vec<usize> = if gq.is_empty() && active_col_filters.is_empty() {
            (0..self.rows.len()).collect()
        } else {
            (0..self.rows.len())
                .filter(|&ri| {
                    let cells_l = &self.row_cells_lower[ri];
                    if !gq.is_empty()
                        && !cells_l.iter().any(|c| c.contains(&gq))
                        && !self.row_id_lower[ri].contains(&gq)
                    {
                        return false;
                    }
                    for (ci, fq) in &active_col_filters {
                        let cell = cells_l.get(*ci).map(String::as_str).unwrap_or("");
                        if !cell.contains(fq.as_str()) {
                            return false;
                        }
                    }
                    true
                })
                .collect()
        };

        if !self.sorts.is_empty() {
            idxs.sort_by(|&a, &b| {
                for &(ci, dir) in &self.sorts {
                    let kind = self
                        .columns
                        .get(ci)
                        .map(|c| c.kind)
                        .unwrap_or(DataColumnKind::Text);
                    let ord = match kind {
                        DataColumnKind::Number
                        | DataColumnKind::Currency
                        | DataColumnKind::Progress => {
                            let va = self.rows[a].cells.get(ci).map(String::as_str).unwrap_or("");
                            let vb = self.rows[b].cells.get(ci).map(String::as_str).unwrap_or("");
                            let na = parse_numeric(va);
                            let nb = parse_numeric(vb);
                            match (na, nb) {
                                (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(Ordering::Equal),
                                _ => {
                                    let la = self.row_cells_lower[a]
                                        .get(ci)
                                        .map(String::as_str)
                                        .unwrap_or("");
                                    let lb = self.row_cells_lower[b]
                                        .get(ci)
                                        .map(String::as_str)
                                        .unwrap_or("");
                                    la.cmp(lb)
                                }
                            }
                        }
                        _ => {
                            let la = self.row_cells_lower[a]
                                .get(ci)
                                .map(String::as_str)
                                .unwrap_or("");
                            let lb = self.row_cells_lower[b]
                                .get(ci)
                                .map(String::as_str)
                                .unwrap_or("");
                            la.cmp(lb)
                        }
                    };
                    if ord != Ordering::Equal {
                        return match dir {
                            SortDirection::Asc => ord,
                            SortDirection::Desc => ord.reverse(),
                        };
                    }
                }
                Ordering::Equal
            });
        }
        idxs
    }

    pub(super) fn compute_aggregation(
        &self,
        col_idx: usize,
        row_indices: &[usize],
    ) -> Option<String> {
        let col = self.columns.get(col_idx)?;
        let agg = col.aggregation?;
        if agg == DataAggregation::Count {
            return Some(format!("Count: {}", row_indices.len()));
        }
        let nums: Vec<f64> = row_indices
            .iter()
            .filter_map(|&ri| {
                self.rows[ri]
                    .cells
                    .get(col_idx)
                    .and_then(|s| parse_numeric(s))
            })
            .collect();
        if nums.is_empty() {
            return Some("—".into());
        }
        let val = match agg {
            DataAggregation::Count => nums.len() as f64,
            DataAggregation::Sum => nums.iter().sum(),
            DataAggregation::Avg => nums.iter().sum::<f64>() / nums.len() as f64,
            DataAggregation::Min => nums.iter().copied().fold(f64::INFINITY, f64::min),
            DataAggregation::Max => nums.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        };
        let prefix = match agg {
            DataAggregation::Sum => "Σ ",
            DataAggregation::Avg => "Avg ",
            DataAggregation::Min => "Min ",
            DataAggregation::Max => "Max ",
            DataAggregation::Count => "",
        };
        Some(match col.kind {
            DataColumnKind::Currency => format!("{prefix}${val:.0}"),
            DataColumnKind::Progress => format!("{prefix}{val:.0}%"),
            _ => format!("{prefix}{val:.1}"),
        })
    }

    pub(super) fn build_display_entries(&self, filtered: &[usize]) -> Vec<DisplayEntry> {
        if let Some(gcol) = self.group_by_col {
            let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
            for &ri in filtered {
                let key = self.rows[ri]
                    .cells
                    .get(gcol)
                    .cloned()
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "(Empty)".into());
                groups.entry(key).or_default().push(ri);
            }
            // Pick first numeric/currency column for group subtotal badge if available
            let sum_col = self
                .columns
                .iter()
                .position(|c| matches!(c.kind, DataColumnKind::Currency | DataColumnKind::Number));
            let mut out = Vec::new();
            for (gkey, rlist) in groups {
                let collapsed = self.collapsed_groups.contains(&gkey);
                let sum_hint = sum_col.map(|sc| {
                    let total: f64 = rlist
                        .iter()
                        .filter_map(|&ri| {
                            self.rows[ri].cells.get(sc).and_then(|s| parse_numeric(s))
                        })
                        .sum();
                    if self.columns[sc].kind == DataColumnKind::Currency {
                        format!("${total:.0}")
                    } else {
                        format!("{total:.0}")
                    }
                });
                out.push(DisplayEntry::GroupHeader {
                    key: gkey,
                    count: rlist.len(),
                    sum_hint,
                    collapsed,
                });
                if !collapsed {
                    for ri in rlist {
                        out.push(DisplayEntry::Row { row_idx: ri });
                    }
                }
            }
            out
        } else {
            filtered
                .iter()
                .map(|&row_idx| DisplayEntry::Row { row_idx })
                .collect()
        }
    }
}
