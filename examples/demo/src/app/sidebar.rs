use super::DemoApp;
use crate::routes::DemoPage;
use gpui::*;
use gpui_fluent_widgets::prelude::*;

impl DemoApp {
    pub(super) fn build_sidebar_items(&self) -> Vec<NavigationItem> {
        let leaf = |p: DemoPage, label: &str, icon: &'static str| {
            NavigationItem::new(p.route_key(), label, icon)
        };
        let group = |key: &str, label: &str, icon: &'static str, children: Vec<NavigationItem>| {
            NavigationItem::new(key, label, icon)
                .position(NavigationItemPosition::Scroll)
                .children(children)
        };

        vec![
            NavigationItem::new("home", "Overview", "home").position(NavigationItemPosition::Top),
            group(
                "grp-window",
                "Window",
                "layout",
                vec![
                    leaf(DemoPage::FramelessWindow, "FramelessWindow", "maximize"),
                    leaf(DemoPage::PopupWindow, "PopupWindow", "external-link"),
                ],
            ),
            group(
                "grp-layout",
                "Layout",
                "grid",
                vec![
                    leaf(DemoPage::Center, "Center", "layout"),
                    leaf(DemoPage::Flex, "Flex", "layers"),
                    leaf(DemoPage::Group, "Group", "layout"),
                    leaf(DemoPage::Stack, "Stack", "layers"),
                    leaf(DemoPage::Space, "Space", "minus"),
                    leaf(DemoPage::SimpleGrid, "SimpleGrid", "grid"),
                    leaf(DemoPage::Grid, "Grid", "grid"),
                    leaf(DemoPage::Splitter, "Splitter", "split"),
                ],
            ),
            group(
                "grp-combobox",
                "Combobox",
                "search",
                vec![
                    leaf(DemoPage::Autocomplete, "Autocomplete", "search"),
                    leaf(DemoPage::Cascader, "Cascader", "chevron-right"),
                    leaf(DemoPage::Combobox, "Combobox", "list"),
                    leaf(DemoPage::ComboboxPopover, "ComboboxPopover", "filter"),
                    leaf(DemoPage::MultiSelect, "MultiSelect", "check-circle"),
                    leaf(DemoPage::Pill, "Pill", "tag"),
                    leaf(DemoPage::Select, "Select", "chevron-down"),
                    leaf(DemoPage::TagsInput, "TagsInput", "tag"),
                    leaf(DemoPage::TreeSelect, "TreeSelect", "folder"),
                ],
            ),
            group(
                "grp-inputs",
                "Inputs",
                "sliders",
                vec![
                    leaf(DemoPage::PushButton, "PushButton", "zap"),
                    leaf(DemoPage::SwitchButton, "SwitchButton", "sliders"),
                    leaf(DemoPage::CheckBox, "CheckBox", "check"),
                    leaf(DemoPage::RadioButton, "RadioButton", "check-circle"),
                    leaf(DemoPage::Slider, "Slider", "sliders"),
                    leaf(DemoPage::SpinBox, "SpinBox", "plus"),
                    leaf(DemoPage::TextInput, "TextInput", "edit"),
                    leaf(DemoPage::PinInput, "PinInput", "lock"),
                    leaf(DemoPage::FilePicker, "FilePicker", "folder"),
                    leaf(DemoPage::ShortcutPicker, "ShortcutPicker", "terminal"),
                    leaf(DemoPage::ColorPicker, "ColorPicker", "palette"),
                ],
            ),
            group(
                "grp-datetime",
                "Date & Time",
                "calendar",
                vec![
                    leaf(DemoPage::CalendarPicker, "CalendarPicker", "calendar"),
                    leaf(DemoPage::DatePicker, "DatePicker", "calendar"),
                    leaf(DemoPage::TimePicker, "TimePicker", "clock"),
                ],
            ),
            group(
                "grp-nav",
                "Navigation",
                "sidebar",
                vec![
                    leaf(DemoPage::Pivot, "Pivot", "layout"),
                    leaf(DemoPage::BreadcrumbBar, "BreadcrumbBar", "chevron-right"),
                    leaf(DemoPage::SegmentedWidget, "SegmentedWidget", "layout"),
                    leaf(DemoPage::TabBar, "TabBar", "layers"),
                    leaf(DemoPage::StepBar, "StepBar", "check-circle"),
                    leaf(DemoPage::StackedWidget, "StackedWidget", "layers"),
                    leaf(DemoPage::CommandBar, "CommandBar", "more"),
                ],
            ),
            group(
                "grp-overlays",
                "Overlays",
                "layers",
                vec![
                    leaf(DemoPage::LoadingOverlay, "LoadingOverlay", "refresh"),
                    leaf(DemoPage::Popover, "Popover", "message"),
                    leaf(DemoPage::Tooltip, "Tooltip", "info"),
                    leaf(DemoPage::RoundMenu, "RoundMenu", "menu"),
                    leaf(DemoPage::Flyout, "Flyout", "sparkles"),
                    leaf(DemoPage::TeachingTip, "TeachingTip", "help"),
                    leaf(DemoPage::MessageBox, "MessageBox", "alert-triangle"),
                ],
            ),
            group(
                "grp-feedback",
                "Feedback & Status",
                "bell",
                vec![
                    leaf(DemoPage::InfoBar, "InfoBar & Toast", "bell"),
                    leaf(DemoPage::InfoBadge, "InfoBadge", "star"),
                    leaf(DemoPage::ProgressBar, "ProgressBar", "gauge"),
                    leaf(DemoPage::StateToolTip, "StateToolTip", "info"),
                ],
            ),
            group(
                "grp-data",
                "Data Display",
                "storage",
                vec![
                    leaf(DemoPage::DataTable, "DataTable", "grid"),
                    leaf(DemoPage::VirtualizedList, "VirtualizedList", "list"),
                    leaf(DemoPage::TreeView, "TreeView", "folder"),
                    leaf(DemoPage::Avatar, "Avatar", "users"),
                    leaf(DemoPage::Gallery, "Gallery", "image"),
                    leaf(DemoPage::ImageCarousel, "ImageCarousel", "image"),
                    leaf(DemoPage::FlipView, "FlipView", "swap"),
                    leaf(DemoPage::CodeView, "CodeView", "code"),
                ],
            ),
            group(
                "grp-media",
                "Media & Charts",
                "chart",
                vec![
                    leaf(DemoPage::MediaPlayer, "MediaPlayer", "play"),
                    leaf(DemoPage::Charts, "Charts", "chart"),
                    leaf(DemoPage::ChatView, "ChatView", "message"),
                ],
            ),
            NavigationItem::new("grp-settings", "Settings & Theme", "settings")
                .position(NavigationItemPosition::Bottom)
                .children(vec![
                    leaf(DemoPage::SettingCards, "SettingCards", "settings"),
                    leaf(DemoPage::ThemeAndSkins, "Theme & Skins", "palette"),
                ]),
        ]
    }

    pub(crate) fn open_sidebar_submenu(
        &mut self,
        group_key: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let anchor_key = format!("demo-rail-grp-{group_key}");
        if self.popups.is_open(&anchor_key) {
            self.collapsed_submenu_group = None;
            self.close_popovers(cx);
            cx.notify();
            return;
        }
        if self.popups.was_just_dismissed(&anchor_key) {
            return;
        }
        let t = self.theme();
        self.collapsed_submenu_group = Some(group_key.clone());
        let opts = PopupWindowOptions {
            placement: PopoverPlacement::RightStart,
            gap_px: 6.0,
            size: size(px(224.0), px(260.0)),
            focus: true,
            dismiss_on_blur: true,
            auto_size: true,
            fit_content_width: true,
            follow_window: self.popup_follow_window,
            max_size: size(px(280.0), px(440.0)),
            surface_bg: Some(t.bg_popup),
            motion: t.motion,
            ..Default::default()
        };
        let entity = cx.entity().clone();
        let grp_for_render = group_key.clone();
        let key_for_dismiss = anchor_key.clone();
        self.popups.open(
            anchor_key,
            window,
            entity,
            opts,
            None,
            move |app, _win, cx| {
                let t = app.theme();
                let items = app.build_sidebar_items();
                if let Some(group) = items.iter().find(|i| i.route_key == grp_for_render) {
                    navigation_submenu_popup(
                        t,
                        "rail-subpop",
                        group,
                        app.page.route_key(),
                        cx.listener(|this, route: &String, _, cx| {
                            if let Some(p) = DemoPage::from_route(route) {
                                this.collapsed_submenu_group = None;
                                this.navigate_to(p, cx);
                            }
                        }),
                    )
                    .into_any_element()
                } else {
                    div().into_any_element()
                }
            },
            move |app, cx| {
                app.collapsed_submenu_group = None;
                app.popups.mark_closed(&key_for_dismiss);
                cx.notify();
            },
            cx,
        );
        cx.notify();
    }
}
