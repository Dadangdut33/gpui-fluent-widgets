use gpui::{Rgba, rgb, rgba};

/// Parsed HSV color representation (`h`: 0..360, `s`: 0..1, `v`: 0..1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hsv {
    pub h: f32,
    pub s: f32,
    pub v: f32,
}

/// Accent shade ramp defining a 7-step accent shade ramp (`Primary`, `Dark1..3`, `Light1..3`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemeColorSet {
    pub primary: Rgba,
    pub dark_1: Rgba,
    pub dark_2: Rgba,
    pub dark_3: Rgba,
    pub light_1: Rgba,
    pub light_2: Rgba,
    pub light_3: Rgba,
}

impl ThemeColorSet {
    pub fn from_primary(primary: Rgba) -> Self {
        let hsv = rgb_to_hsv(primary);
        Self {
            primary,
            dark_1: hsv_to_rgb(Hsv {
                h: hsv.h,
                s: (hsv.s * 1.06).min(1.0),
                v: (hsv.v * 0.88).max(0.0),
            }),
            dark_2: hsv_to_rgb(Hsv {
                h: hsv.h,
                s: (hsv.s * 1.12).min(1.0),
                v: (hsv.v * 0.74).max(0.0),
            }),
            dark_3: hsv_to_rgb(Hsv {
                h: hsv.h,
                s: (hsv.s * 1.18).min(1.0),
                v: (hsv.v * 0.58).max(0.0),
            }),
            light_1: hsv_to_rgb(Hsv {
                h: hsv.h,
                s: (hsv.s * 0.85).max(0.0),
                v: (hsv.v * 1.08).min(1.0),
            }),
            light_2: hsv_to_rgb(Hsv {
                h: hsv.h,
                s: (hsv.s * 0.65).max(0.0),
                v: (hsv.v * 1.18).min(1.0),
            }),
            light_3: hsv_to_rgb(Hsv {
                h: hsv.h,
                s: (hsv.s * 0.42).max(0.0),
                v: (hsv.v * 1.28).min(1.0),
            }),
        }
    }
}

/// Curated Windows Fluent accent color presets (`FluentThemeColor`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FluentThemeColor {
    YellowGold,
    Gold,
    OrangeBright,
    OrangeDark,
    Rust,
    PaleRust,
    BrickRed,
    ModRed,
    PaleRed,
    Red,
    RoseBright,
    Rose,
    PlumLight,
    Plum,
    OrchidLight,
    Orchid,
    DefaultBlue,
    NavyBlue,
    PurpleShadow,
    PurpleShadowDark,
    IrisPastel,
    IrisSpring,
    VioletRedLight,
    VioletRed,
    CoolBlueBright,
    CoolBlur,
    Seafoam,
    SeafoamTeal,
    MintLight,
    MintDark,
    TurfGreen,
    SportGreen,
    Gray,
    GrayBrown,
    SteelBlue,
    MetalBlue,
    PaleMoss,
    Moss,
    MeadowGreen,
    Green,
    Overcast,
    Storm,
    BlueGray,
    GrayDark,
    LiddyGreen,
    Sage,
    CamouflageDesert,
    Camouflage,
    Cyan,
}

impl FluentThemeColor {
    pub const ALL: &'static [Self] = &[
        Self::DefaultBlue,
        Self::Cyan,
        Self::Seafoam,
        Self::SeafoamTeal,
        Self::MintDark,
        Self::Green,
        Self::MeadowGreen,
        Self::Moss,
        Self::YellowGold,
        Self::Gold,
        Self::OrangeBright,
        Self::OrangeDark,
        Self::Rust,
        Self::BrickRed,
        Self::Red,
        Self::RoseBright,
        Self::Rose,
        Self::Plum,
        Self::Orchid,
        Self::IrisSpring,
        Self::PurpleShadow,
        Self::NavyBlue,
        Self::SteelBlue,
        Self::BlueGray,
        Self::Gray,
        Self::Storm,
        Self::GrayDark,
        Self::Sage,
    ];

    pub fn hex(self) -> u32 {
        match self {
            Self::YellowGold => 0xffb900,
            Self::Gold => 0xff8c00,
            Self::OrangeBright => 0xf7630c,
            Self::OrangeDark => 0xca5010,
            Self::Rust => 0xda3b01,
            Self::PaleRust => 0xef6950,
            Self::BrickRed => 0xd13438,
            Self::ModRed => 0xff4343,
            Self::PaleRed => 0xe74856,
            Self::Red => 0xe81123,
            Self::RoseBright => 0xea005e,
            Self::Rose => 0xc30052,
            Self::PlumLight => 0xe3008c,
            Self::Plum => 0xbf0077,
            Self::OrchidLight => 0xc239b3,
            Self::Orchid => 0x9a0089,
            Self::DefaultBlue => 0x0078d4,
            Self::NavyBlue => 0x0063b1,
            Self::PurpleShadow => 0x8e8cd8,
            Self::PurpleShadowDark => 0x6b69d6,
            Self::IrisPastel => 0x8764b8,
            Self::IrisSpring => 0x744da9,
            Self::VioletRedLight => 0xb146c2,
            Self::VioletRed => 0x881798,
            Self::CoolBlueBright => 0x0099bc,
            Self::CoolBlur => 0x2d7d9a,
            Self::Seafoam => 0x00b7c3,
            Self::SeafoamTeal => 0x038387,
            Self::MintLight => 0x00b294,
            Self::MintDark => 0x018574,
            Self::TurfGreen => 0x00cc6a,
            Self::SportGreen => 0x10893e,
            Self::Gray => 0x7a7574,
            Self::GrayBrown => 0x5d5a58,
            Self::SteelBlue => 0x68768a,
            Self::MetalBlue => 0x515c6b,
            Self::PaleMoss => 0x567c73,
            Self::Moss => 0x486860,
            Self::MeadowGreen => 0x498205,
            Self::Green => 0x107c10,
            Self::Overcast => 0x767676,
            Self::Storm => 0x4c4a48,
            Self::BlueGray => 0x69797e,
            Self::GrayDark => 0x4a5459,
            Self::LiddyGreen => 0x647c64,
            Self::Sage => 0x525e54,
            Self::CamouflageDesert => 0x847545,
            Self::Camouflage => 0x7e735f,
            Self::Cyan => 0x22d3ee,
        }
    }

    pub fn color(self) -> Rgba {
        rgb(self.hex())
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::DefaultBlue => "Default Blue",
            Self::Cyan => "Cyan",
            Self::Seafoam => "Seafoam",
            Self::SeafoamTeal => "Seafoam Teal",
            Self::MintDark => "Mint Dark",
            Self::Green => "Green",
            Self::MeadowGreen => "Meadow Green",
            Self::Moss => "Moss",
            Self::YellowGold => "Yellow Gold",
            Self::Gold => "Gold",
            Self::OrangeBright => "Orange Bright",
            Self::OrangeDark => "Orange Dark",
            Self::Rust => "Rust",
            Self::BrickRed => "Brick Red",
            Self::Red => "Red",
            Self::RoseBright => "Rose Bright",
            Self::Rose => "Rose",
            Self::Plum => "Plum",
            Self::Orchid => "Orchid",
            Self::IrisSpring => "Iris Spring",
            Self::PurpleShadow => "Purple Shadow",
            Self::NavyBlue => "Navy Blue",
            Self::SteelBlue => "Steel Blue",
            Self::BlueGray => "Blue Gray",
            Self::Gray => "Gray",
            Self::Storm => "Storm",
            Self::GrayDark => "Gray Dark",
            Self::Sage => "Sage",
            _ => "Accent",
        }
    }
}

/// Semantic system status colors matching Windows 11 & `FluentSystemColor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FluentSystemColor {
    SuccessForeground,
    CautionForeground,
    CriticalForeground,
    SuccessBackground,
    CautionBackground,
    CriticalBackground,
}

impl FluentSystemColor {
    pub fn color(self, is_dark: bool) -> Rgba {
        match (self, is_dark) {
            (Self::SuccessForeground, true) => rgb(0x6ccb5f),
            (Self::SuccessForeground, false) => rgb(0x0f7b0f),
            (Self::CautionForeground, true) => rgb(0xfce100),
            (Self::CautionForeground, false) => rgb(0x9d5d00),
            (Self::CriticalForeground, true) => rgb(0xff99a4),
            (Self::CriticalForeground, false) => rgb(0xc42b1c),
            (Self::SuccessBackground, true) => rgba(0x393d1baa),
            (Self::SuccessBackground, false) => rgb(0xdff6dd),
            (Self::CautionBackground, true) => rgba(0x433519aa),
            (Self::CautionBackground, false) => rgb(0xfff4ce),
            (Self::CriticalBackground, true) => rgba(0x442726aa),
            (Self::CriticalBackground, false) => rgb(0xfde7e9),
        }
    }
}

/// Color tint/contrast helper analogous to `ColorTinter`.
pub struct ColorTinter;

impl ColorTinter {
    /// Returns black or white text with better luminance contrast against `bg`.
    pub fn contrasting_text(bg: Rgba) -> Rgba {
        let luma = 0.2126 * bg.r + 0.7152 * bg.g + 0.0722 * bg.b;
        if luma > 0.56 {
            rgb(0x111111)
        } else {
            rgb(0xffffff)
        }
    }

    pub fn tint(base: Rgba, factor: f32) -> Rgba {
        mix_rgba(base, rgb(0xffffff), factor.clamp(0.0, 1.0))
    }

    pub fn shade(base: Rgba, factor: f32) -> Rgba {
        mix_rgba(base, rgb(0x000000), factor.clamp(0.0, 1.0))
    }
}

pub fn parse_hex_color(hex: &str, fallback: Rgba) -> Rgba {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() == 6
        && let Ok(val) = u32::from_str_radix(clean, 16)
    {
        return rgb(val);
    }
    if clean.len() == 8
        && let Ok(val) = u32::from_str_radix(clean, 16)
    {
        return rgba(val);
    }
    fallback
}

pub fn format_hex(c: Rgba, include_alpha: bool) -> String {
    let r = (c.r.clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (c.g.clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (c.b.clamp(0.0, 1.0) * 255.0).round() as u8;
    if include_alpha {
        let a = (c.a.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
    } else {
        format!("#{r:02X}{g:02X}{b:02X}")
    }
}

pub fn rgba_with_alpha(c: Rgba, a: f32) -> Rgba {
    Rgba {
        a: a.clamp(0.0, 1.0),
        ..c
    }
}

pub fn mix_rgba(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let k = t.clamp(0.0, 1.0);
    Rgba {
        r: a.r + (b.r - a.r) * k,
        g: a.g + (b.g - a.g) * k,
        b: a.b + (b.b - a.b) * k,
        a: a.a + (b.a - a.a) * k,
    }
}

pub fn rgb_to_hsv(c: Rgba) -> Hsv {
    let r = c.r.clamp(0.0, 1.0);
    let g = c.g.clamp(0.0, 1.0);
    let b = c.b.clamp(0.0, 1.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let h = if delta <= 1e-6 {
        0.0
    } else if (max - r).abs() <= 1e-6 {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if (max - g).abs() <= 1e-6 {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    let s = if max <= 1e-6 { 0.0 } else { delta / max };
    Hsv { h, s, v: max }
}

pub fn hsv_to_rgb(hsv: Hsv) -> Rgba {
    let h = hsv.h.rem_euclid(360.0);
    let s = hsv.s.clamp(0.0, 1.0);
    let v = hsv.v.clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let m = v - c;
    let (r1, g1, b1) = match h as u32 {
        0..=59 => (c, x, 0.0),
        60..=119 => (x, c, 0.0),
        120..=179 => (0.0, c, x),
        180..=239 => (0.0, x, c),
        240..=299 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Rgba {
        r: r1 + m,
        g: g1 + m,
        b: b1 + m,
        a: 1.0,
    }
}
