use super::state::FluentDataTable;

impl FluentDataTable {
    pub fn export_csv(&self, only_selected: bool) -> String {
        let vis_cols = self.visible_column_indices();
        let filtered = self.filtered_and_sorted_indices();
        let escape = |s: &str| {
            if s.contains(',') || s.contains('"') || s.contains('\n') {
                format!("\"{}\"", s.replace('"', "\"\""))
            } else {
                s.to_string()
            }
        };
        let mut out = String::new();
        let hdr: Vec<String> = vis_cols
            .iter()
            .map(|&ci| escape(&self.columns[ci].header))
            .collect();
        out.push_str(&hdr.join(","));
        out.push('\n');
        for ri in filtered {
            let row = &self.rows[ri];
            if only_selected && !self.selected_ids.contains(&row.id) {
                continue;
            }
            let line: Vec<String> = vis_cols
                .iter()
                .map(|&ci| escape(row.cells.get(ci).map(String::as_str).unwrap_or("")))
                .collect();
            out.push_str(&line.join(","));
            out.push('\n');
        }
        out
    }

    pub fn export_json(&self, only_selected: bool) -> String {
        let vis_cols = self.visible_column_indices();
        let filtered = self.filtered_and_sorted_indices();
        let mut objs = Vec::new();
        for ri in filtered {
            let row = &self.rows[ri];
            if only_selected && !self.selected_ids.contains(&row.id) {
                continue;
            }
            let mut fields = Vec::new();
            for &ci in &vis_cols {
                let k = self.columns[ci].id.replace('"', "\\\"");
                let v = row
                    .cells
                    .get(ci)
                    .map(String::as_str)
                    .unwrap_or("")
                    .replace('\\', "\\\\")
                    .replace('"', "\\\"");
                fields.push(format!("\"{k}\": \"{v}\""));
            }
            objs.push(format!("  {{ {} }}", fields.join(", ")));
        }
        format!("[\n{}\n]", objs.join(",\n"))
    }
}
