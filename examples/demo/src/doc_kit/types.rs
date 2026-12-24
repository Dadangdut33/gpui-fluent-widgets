use gpui::Rgba;

/// Active documentation tab shown beneath each interactive component playground.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum DocTab {
    #[default]
    Code,
    Parameters,
    Styling,
}

impl DocTab {
    pub(crate) fn as_id(self) -> &'static str {
        match self {
            Self::Code => "code",
            Self::Parameters => "params",
            Self::Styling => "styling",
        }
    }

    pub(crate) fn from_id(id: &str) -> Self {
        match id {
            "params" => Self::Parameters,
            "styling" => Self::Styling,
            _ => Self::Code,
        }
    }
}

/// Single API parameter row for the inline documentation table.
pub(crate) struct PropDoc {
    pub name: &'static str,
    pub ty: &'static str,
    pub default: &'static str,
    pub description: &'static str,
}

impl PropDoc {
    pub const fn new(
        name: &'static str,
        ty: &'static str,
        default: &'static str,
        description: &'static str,
    ) -> Self {
        Self {
            name,
            ty,
            default,
            description,
        }
    }
}

/// Theme token descriptor showing a live color swatch alongside how the widget uses it.
pub(crate) struct StyleTokenDoc {
    pub token: &'static str,
    pub swatch: Option<Rgba>,
    pub usage: &'static str,
}

impl StyleTokenDoc {
    pub const fn color(token: &'static str, swatch: Rgba, usage: &'static str) -> Self {
        Self {
            token,
            swatch: Some(swatch),
            usage,
        }
    }

    pub const fn motion(token: &'static str, usage: &'static str) -> Self {
        Self {
            token,
            swatch: None,
            usage,
        }
    }
}

/// Documentation payload for a dedicated single-component documentation page.
pub(crate) struct ComponentDoc<'a> {
    pub id: &'static str,
    pub title: &'a str,
    pub qt_equiv: &'a str,
    pub summary: &'a str,
    pub props: &'a [PropDoc],
    pub style_tokens: &'a [StyleTokenDoc],
    pub style_notes: &'a [&'a str],
    /// Live Rust code reflecting the exact current preview & parameter values.
    pub code: String,
    /// Typical idiomatic Rust snippet demonstrating how an app uses this component.
    pub typical_code: &'a str,
}
