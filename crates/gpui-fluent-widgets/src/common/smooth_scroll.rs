use serde::{Deserialize, Serialize};

/// Scroll interpolation curve matching `SmoothMode`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum SmoothMode {
    NoSmooth,
    Constant,
    Linear,
    #[default]
    Quadratic,
    Cosine,
}

impl SmoothMode {
    pub const ALL: [Self; 5] = [
        Self::NoSmooth,
        Self::Constant,
        Self::Linear,
        Self::Quadratic,
        Self::Cosine,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::NoSmooth => "Off",
            Self::Constant => "Constant",
            Self::Linear => "Linear",
            Self::Quadratic => "Quadratic",
            Self::Cosine => "Cosine",
        }
    }

    pub fn factor(self, progress: f32) -> f32 {
        let t = progress.clamp(0.0, 1.0);
        match self {
            Self::NoSmooth => 1.0,
            Self::Constant => t,
            Self::Linear => t,
            Self::Quadratic => 1.0 - (1.0 - t) * (1.0 - t),
            Self::Cosine => 0.5 - 0.5 * (t * std::f32::consts::PI).cos(),
        }
    }
}

/// Pure scroll-wheel velocity & easing accumulator (`SmoothScroll` / `AdaptiveSmoothScrollEngine`).
#[derive(Debug, Clone)]
pub struct SmoothScrollEngine {
    pub mode: SmoothMode,
    pub damping: f32,
    pub current: f32,
    pub target: f32,
}

impl Default for SmoothScrollEngine {
    fn default() -> Self {
        Self {
            mode: SmoothMode::Quadratic,
            damping: 0.24,
            current: 0.0,
            target: 0.0,
        }
    }
}

impl SmoothScrollEngine {
    pub fn new(mode: SmoothMode) -> Self {
        Self {
            mode,
            ..Self::default()
        }
    }

    pub fn push_delta(&mut self, delta_px: f32, min_offset: f32, max_offset: f32) {
        self.target = (self.target + delta_px).clamp(min_offset, max_offset);
        if self.mode == SmoothMode::NoSmooth {
            self.current = self.target;
        }
    }

    /// Advances the spring/eased scroll offset toward `target`, returning `(new_offset, still_moving)`.
    pub fn step(&mut self, dt_ratio: f32) -> (f32, bool) {
        if self.mode == SmoothMode::NoSmooth || (self.target - self.current).abs() < 0.25 {
            self.current = self.target;
            return (self.current, false);
        }
        let alpha = self
            .mode
            .factor((self.damping * dt_ratio.max(0.1)).clamp(0.0, 1.0));
        self.current += (self.target - self.current) * alpha;
        (self.current, (self.target - self.current).abs() >= 0.25)
    }

    pub fn jump_to(&mut self, offset: f32) {
        self.current = offset;
        self.target = offset;
    }
}
