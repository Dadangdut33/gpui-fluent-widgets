mod app;
mod cli;
mod doc_kit;
mod pages;
mod routes;

pub(crate) use app::DemoApp;
pub(crate) use routes::{ActivePopover, DemoPage};

use cli::DemoCliArgs;
use gpui::*;
use gpui_fluent_widgets::prelude::*;
use gpui_platform::application;

fn main() {
    let cli = DemoCliArgs::parse();
    let initial_backdrop = cli.initial_backdrop;
    application().with_assets(FluentAssets).run(move |cx| {
        let win_bounds =
            WindowBounds::Windowed(Bounds::centered(None, size(px(1320.0), px(840.0)), cx));
        let opts = fluent_frameless_window_options_with_backdrop(
            format!("gpui-fluent-widgets v{VERSION} — Interactive Docs"),
            win_bounds,
            Some(size(px(960.0), px(640.0))),
            initial_backdrop,
        );
        cx.open_window(opts, move |window, cx| {
            cx.new(|cx| DemoApp::new(cli, window, cx))
        })
        .detach();
        cx.activate(true);
    });
}
