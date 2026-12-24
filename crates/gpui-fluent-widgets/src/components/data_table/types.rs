use crate::components::status::InfoBadgeLevel;

// ---------------------------------------------------------------------------
// Schema, Row Model & Events
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DataColumnAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DataColumnKind {
    #[default]
    Text,
    Number,
    Currency,
    Badge,
    Progress,
    Boolean,
    Date,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DataColumnPin {
    #[default]
    None,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataAggregation {
    Count,
    Sum,
    Avg,
    Min,
    Max,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DataSelectionMode {
    None,
    Single,
    #[default]
    Multiple,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TableDensity {
    Compact,
    #[default]
    Standard,
    Comfortable,
}

impl TableDensity {
    pub fn row_height(self) -> f32 {
        match self {
            Self::Compact => 30.0,
            Self::Standard => 38.0,
            Self::Comfortable => 46.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Standard => "Standard",
            Self::Comfortable => "Comfortable",
        }
    }
}

/// Column specification for [`FluentDataTable`](super::FluentDataTable).
#[derive(Debug, Clone)]
pub struct DataTableColumn {
    pub id: String,
    pub header: String,
    pub width_px: f32,
    pub default_width_px: f32,
    pub min_width_px: f32,
    pub max_width_px: f32,
    pub align: DataColumnAlign,
    pub kind: DataColumnKind,
    pub sortable: bool,
    pub filterable: bool,
    pub resizable: bool,
    pub editable: bool,
    pub hideable: bool,
    pub pin: DataColumnPin,
    pub aggregation: Option<DataAggregation>,
}

impl DataTableColumn {
    pub fn new(id: impl Into<String>, header: impl Into<String>, width_px: f32) -> Self {
        let w = width_px.max(60.0);
        Self {
            id: id.into(),
            header: header.into(),
            width_px: w,
            default_width_px: w,
            min_width_px: 64.0,
            max_width_px: 520.0,
            align: DataColumnAlign::Left,
            kind: DataColumnKind::Text,
            sortable: true,
            filterable: true,
            resizable: true,
            editable: false,
            hideable: true,
            pin: DataColumnPin::None,
            aggregation: None,
        }
    }

    pub fn kind(mut self, kind: DataColumnKind) -> Self {
        self.kind = kind;
        if matches!(kind, DataColumnKind::Number | DataColumnKind::Currency) {
            self.align = DataColumnAlign::Right;
        }
        self
    }

    pub fn align(mut self, align: DataColumnAlign) -> Self {
        self.align = align;
        self
    }

    pub fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    pub fn pin(mut self, pin: DataColumnPin) -> Self {
        self.pin = pin;
        self
    }

    pub fn aggregation(mut self, agg: DataAggregation) -> Self {
        self.aggregation = Some(agg);
        self
    }

    pub fn hideable(mut self, hideable: bool) -> Self {
        self.hideable = hideable;
        self
    }
}

/// Row entry for [`FluentDataTable`](super::FluentDataTable).
#[derive(Debug, Clone)]
pub struct DataTableRow {
    pub id: String,
    pub cells: Vec<String>,
    pub detail_summary: Option<String>,
    pub detail_fields: Vec<(String, String)>,
    pub disabled: bool,
}

impl DataTableRow {
    pub fn new(id: impl Into<String>, cells: Vec<String>) -> Self {
        Self {
            id: id.into(),
            cells,
            detail_summary: None,
            detail_fields: Vec::new(),
            disabled: false,
        }
    }

    pub fn with_detail(
        mut self,
        summary: impl Into<String>,
        fields: Vec<(String, String)>,
    ) -> Self {
        self.detail_summary = Some(summary.into());
        self.detail_fields = fields;
        self
    }
}

/// Events emitted by [`FluentDataTable`](super::FluentDataTable) to parent views.
#[derive(Debug, Clone)]
pub enum DataTableEvent {
    SelectionChanged(Vec<String>),
    CellEdited {
        row_id: String,
        col_id: String,
        new_value: String,
    },
    RowsDeleted(Vec<String>),
    Exported {
        format: &'static str,
        row_count: usize,
        payload: String,
    },
    RowAction {
        action: &'static str,
        row_id: String,
    },
}

pub(super) fn parse_numeric(s: &str) -> Option<f64> {
    let cleaned: String = s
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, '.' | '-'))
        .collect();
    cleaned.parse::<f64>().ok()
}

pub(super) fn status_badge_tone(val: &str) -> InfoBadgeLevel {
    let lower = val.to_lowercase();
    if matches!(
        lower.as_str(),
        "active" | "healthy" | "online" | "paid" | "completed" | "shipped" | "true" | "ok"
    ) {
        InfoBadgeLevel::Success
    } else if matches!(
        lower.as_str(),
        "pending" | "warning" | "review" | "paused" | "degraded" | "trial"
    ) {
        InfoBadgeLevel::Warning
    } else if matches!(
        lower.as_str(),
        "error" | "failed" | "critical" | "offline" | "blocked" | "cancelled" | "overdue"
    ) {
        InfoBadgeLevel::Error
    } else {
        InfoBadgeLevel::Info
    }
}

/// Row rendering item in either flat or grouped display.
#[derive(Debug, Clone)]
pub(super) enum DisplayEntry {
    GroupHeader {
        key: String,
        count: usize,
        sum_hint: Option<String>,
        collapsed: bool,
    },
    Row {
        row_idx: usize,
    },
}
