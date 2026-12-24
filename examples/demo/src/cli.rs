use crate::routes::DemoPage;
use gpui_fluent_widgets::prelude::{ThemeMode, WindowBackdrop};

pub(crate) struct DemoCliArgs {
    pub(crate) initial_page: DemoPage,
    pub(crate) initial_theme: ThemeMode,
    pub(crate) initial_backdrop: WindowBackdrop,
}

impl DemoCliArgs {
    pub(crate) fn parse() -> Self {
        let mut out = Self {
            initial_page: DemoPage::Home,
            initial_theme: ThemeMode::System,
            initial_backdrop: WindowBackdrop::Opaque,
        };
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--page" => {
                    if let Some(val) = args.next()
                        && let Some(p) = DemoPage::from_route(&val)
                    {
                        out.initial_page = p;
                    }
                }
                "--theme" => {
                    if let Some(val) = args.next() {
                        out.initial_theme = match val.to_lowercase().as_str() {
                            "dark" => ThemeMode::Dark,
                            "light" => ThemeMode::Light,
                            _ => ThemeMode::System,
                        };
                    }
                }
                "--backdrop" => {
                    if let Some(val) = args.next() {
                        out.initial_backdrop = match val.to_lowercase().as_str() {
                            "mica" => WindowBackdrop::Mica,
                            "mica-alt" | "mica_alt" => WindowBackdrop::MicaAlt,
                            "acrylic" => WindowBackdrop::Acrylic,
                            "transparent" => WindowBackdrop::Transparent,
                            _ => WindowBackdrop::Opaque,
                        };
                    }
                }
                _ => {}
            }
        }
        out
    }
}
