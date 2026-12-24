use gpui_fluent_widgets::prelude::*;

pub(crate) fn build_sample_table_columns() -> Vec<DataTableColumn> {
    vec![
        DataTableColumn::new("name", "Engineer", 175.0)
            .editable(true)
            .pin(DataColumnPin::Left)
            .aggregation(DataAggregation::Count),
        DataTableColumn::new("dept", "Department", 125.0).editable(true),
        DataTableColumn::new("status", "Status", 110.0).kind(DataColumnKind::Badge),
        DataTableColumn::new("progress", "Sprint", 130.0)
            .kind(DataColumnKind::Progress)
            .aggregation(DataAggregation::Avg),
        DataTableColumn::new("budget", "Budget", 110.0)
            .kind(DataColumnKind::Currency)
            .editable(true)
            .aggregation(DataAggregation::Sum),
        DataTableColumn::new("remote", "Remote", 90.0).kind(DataColumnKind::Boolean),
        DataTableColumn::new("region", "Region", 110.0),
    ]
}

pub(crate) fn build_sample_table_rows(count: usize) -> Vec<DataTableRow> {
    let names = [
        "Alice Tanaka",
        "Bob Santoso",
        "Charlie Rivera",
        "Diana Chen",
        "Evan Park",
        "Farah Al-Mansoor",
        "Gavin O'Connor",
        "Hana Suzuki",
        "Ivan Petrov",
        "Julia Weber",
        "Kenji Sato",
        "Liam Brooks",
    ];
    let depts = ["Core UI", "Graphics", "Platform", "Runtime", "Design"];
    let statuses = ["Active", "Pending", "Active", "Review", "Active", "Offline"];
    let regions = ["APAC", "EMEA", "NA-West", "NA-East"];

    (0..count)
        .map(|i| {
            let name = if i < names.len() {
                names[i].to_string()
            } else {
                format!("{} #{}", names[i % names.len()], i + 1)
            };
            let dept = depts[i % depts.len()];
            let status = statuses[i % statuses.len()];
            let sprint = 25 + ((i * 19) % 76);
            let budget = 4200 + ((i * 733) % 14500);
            let remote = if i % 3 != 0 { "true" } else { "false" };
            let region = regions[i % regions.len()];
            DataTableRow::new(
                format!("emp-{}", i + 1),
                vec![
                    name.clone(),
                    dept.to_string(),
                    status.to_string(),
                    format!("{sprint}%"),
                    format!("${budget}"),
                    remote.to_string(),
                    region.to_string(),
                ],
            )
            .with_detail(
                format!("{name} leads key deliverables in the {dept} team ({region}). Double-click editable cells to modify values inline."),
                vec![
                    ("Employee ID".into(), format!("EMP-{:05}", i + 1)),
                    ("Role".into(), format!("Senior {dept} Engineer")),
                    ("Region".into(), region.to_string()),
                    ("Allocated Budget".into(), format!("${budget}")),
                ],
            )
        })
        .collect()
}
