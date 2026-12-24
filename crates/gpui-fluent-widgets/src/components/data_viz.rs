use gpui::Rgba;

mod bar_line;
mod chat;
mod radar_scatter;
mod radial;
mod waveform;

/// Single data point for native GPUI `ChartWidget` visualizations.
#[derive(Debug, Clone)]
pub struct ChartPoint {
    pub label: String,
    pub value: f32,
    pub color: Option<Rgba>,
}

pub use bar_line::*;
pub use chat::*;
pub use radar_scatter::*;
pub use radial::*;
pub use waveform::*;
