use crate::doc_kit::doc_page_header;
use crate::{DemoApp, DemoPage};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

/// Home Overview page with searchable component directory jumping straight to every single component page.
pub(crate) fn render_home(app: &DemoApp, t: FluentTheme, cx: &mut Context<DemoApp>) -> Div {
    let q = app.home_search.read(cx).value().trim().to_lowercase();

    let directory: &[(&str, &str, &str, DemoPage)] = &[
        (
            "Window",
            "Frameless Window",
            "Custom borderless Fluent window + Win11 caption bar",
            DemoPage::FramelessWindow,
        ),
        (
            "Window",
            "Popup Window",
            "Auto-sizing floating popup windows with native drop shadow",
            DemoPage::PopupWindow,
        ),
        (
            "Layout",
            "Center",
            "Horizontal & vertical centering container",
            DemoPage::Center,
        ),
        (
            "Layout",
            "Flex",
            "Full flexbox primitive (direction, wrap, gap, align)",
            DemoPage::Flex,
        ),
        (
            "Layout",
            "Group",
            "Horizontal row with spacing, justify, and equal grow",
            DemoPage::Group,
        ),
        (
            "Layout",
            "Stack",
            "Vertical column layout with theme spacing tokens",
            DemoPage::Stack,
        ),
        (
            "Layout",
            "Space",
            "Explicit horizontal/vertical theme spacer",
            DemoPage::Space,
        ),
        (
            "Layout",
            "SimpleGrid",
            "Equal-width responsive multi-column grid",
            DemoPage::SimpleGrid,
        ),
        (
            "Layout",
            "Grid",
            "12-column span/offset/grow flexbox grid",
            DemoPage::Grid,
        ),
        (
            "Layout",
            "Splitter",
            "Interactive draggable multi-pane resizable split layout",
            DemoPage::Splitter,
        ),
        (
            "Combobox",
            "Autocomplete",
            "Debounced async or local filtered suggestions dropdown",
            DemoPage::Autocomplete,
        ),
        (
            "Combobox",
            "Cascader",
            "Multi-column hierarchical cascading picker",
            DemoPage::Cascader,
        ),
        (
            "Combobox",
            "Combobox",
            "Plain & icon-enriched composable dropdown combobox",
            DemoPage::Combobox,
        ),
        (
            "Combobox",
            "ComboboxPopover",
            "Popover-hosted searchable combobox trigger & popup",
            DemoPage::ComboboxPopover,
        ),
        (
            "Combobox",
            "MultiSelect",
            "Multi-value selector with removable pills & filtering",
            DemoPage::MultiSelect,
        ),
        (
            "Combobox",
            "Pill",
            "Compact removable pill chip & PillGroup",
            DemoPage::Pill,
        ),
        (
            "Combobox",
            "Select",
            "Single-value searchable clearable select dropdown",
            DemoPage::Select,
        ),
        (
            "Combobox",
            "TagsInput",
            "Unified pills & freeform tags entry with split chars & suggestions",
            DemoPage::TagsInput,
        ),
        (
            "Combobox",
            "TreeSelect",
            "Searchable hierarchical tree picker (single & multi)",
            DemoPage::TreeSelect,
        ),
        (
            "Inputs",
            "PushButton",
            "Standard, Primary, Danger, Toggle, Pill, Split & Progress buttons",
            DemoPage::PushButton,
        ),
        (
            "Inputs",
            "SpinBox",
            "Numeric stepper with wheel scroll, keyboard input & decimal/comma",
            DemoPage::SpinBox,
        ),
        (
            "Inputs",
            "PinInput",
            "Numeric & alphanumeric OTP/PIN entry with paste support",
            DemoPage::PinInput,
        ),
        (
            "Inputs",
            "FilePicker",
            "Native file and folder chooser dialogs",
            DemoPage::FilePicker,
        ),
        (
            "Inputs",
            "ShortcutPicker",
            "Interactive keyboard shortcut recorder",
            DemoPage::ShortcutPicker,
        ),
        (
            "Date & Time",
            "TimePicker",
            "Popup wheel-column and inline 12h/24h time pickers",
            DemoPage::TimePicker,
        ),
        (
            "Navigation",
            "Pivot",
            "Animated underline tabbed navigation bar with spring-gliding indicator",
            DemoPage::Pivot,
        ),
        (
            "Overlays",
            "LoadingOverlay",
            "Blocking occluding overlay with Ring, Dots & Bars loaders",
            DemoPage::LoadingOverlay,
        ),
        (
            "Overlays",
            "Popover",
            "General-purpose floating popup with 12 placements & follow-window",
            DemoPage::Popover,
        ),
        (
            "Overlays",
            "Tooltip",
            "Hover or controlled tooltip with arrow, shortcut badge & variants",
            DemoPage::Tooltip,
        ),
        (
            "Overlays",
            "RoundMenu",
            "Floating context menu with check/radio & cascading submenus",
            DemoPage::RoundMenu,
        ),
        (
            "Overlays",
            "Flyout",
            "Compact contextual action card without tail",
            DemoPage::Flyout,
        ),
        (
            "Overlays",
            "TeachingTip",
            "Guided onboarding callout with hero band, beak tail & steps",
            DemoPage::TeachingTip,
        ),
        (
            "Overlays",
            "MessageBox",
            "Blocking modal dialogs with pointer occlusion",
            DemoPage::MessageBox,
        ),
        (
            "Feedback",
            "InfoBar & Toast",
            "Global & per-toast positioned notifications with auto-close bar",
            DemoPage::InfoBar,
        ),
        (
            "Feedback",
            "ProgressBar",
            "Determinate & indeterminate bars/rings with Start/Stop",
            DemoPage::ProgressBar,
        ),
        (
            "Data Display",
            "DataTable",
            "High-performance sortable, filterable, paginated & virtualized grid",
            DemoPage::DataTable,
        ),
        (
            "Data Display",
            "CodeView",
            "Syntax-highlighted selectable Rust code viewer with X/Y scrollbars",
            DemoPage::CodeView,
        ),
        (
            "Settings",
            "Theme & Skins",
            "Follow System / Dark / Light, skins, motion & global toast defaults",
            DemoPage::ThemeAndSkins,
        ),
    ];

    let mut cards: Vec<AnyElement> = Vec::new();
    for (idx, (cat, name, desc, target)) in directory.iter().enumerate() {
        if !q.is_empty()
            && !name.to_lowercase().contains(&q)
            && !cat.to_lowercase().contains(&q)
            && !desc.to_lowercase().contains(&q)
        {
            continue;
        }
        let target_page = *target;
        cards.push(
            div()
                .id(SharedString::from(format!("home-dir-{idx}")))
                .p(px(12.0))
                .rounded(px(8.0))
                .bg(t.bg_card)
                .border_1()
                .border_color(t.border_subtle)
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control_hover).border_color(t.accent))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.navigate_to(target_page, cx);
                }))
                .flex()
                .flex_col()
                .gap(px(5.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child((*name).to_string()),
                        )
                        .child(badge(
                            rgba_with_alpha(t.accent, 0.14),
                            t.accent,
                            (*cat).to_string(),
                        )),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(t.text_muted)
                        .child((*desc).to_string()),
                )
                .into_any_element(),
        );
    }

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "OVERVIEW",
            "gpui-fluent-widgets Interactive Docs",
            "Every component has its own dedicated page in the sidebar with live Fluent Properties, styling tokens, and both Live Preview & Typical Usage Rust code.",
        ))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .w(px(340.0))
                        .h(px(32.0))
                        .px(px(10.0))
                        .rounded(px(6.0))
                        .bg(t.bg_input)
                        .border_1()
                        .border_color(t.border_control)
                        .flex()
                        .items_center()
                        .gap(px(7.0))
                        .child(fluent_icon("search", 13.0, t.text_muted))
                        .child(div().flex_1().min_w(px(0.0)).child(app.home_search.clone())),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(push_button(
                            t,
                            "home-open-table",
                            "Open DataTable",
                            ButtonVariant::Primary,
                            cx.listener(|this, _, _, cx| {
                                this.navigate_to(DemoPage::DataTable, cx);
                            }),
                        ))
                        .child(push_button(
                            t,
                            "home-open-toast",
                            "Test Auto-Close Toast",
                            ButtonVariant::Standard,
                            cx.listener(|this, _, _, cx| {
                                this.push_toast(
                                    InfoBarSeverity::Success,
                                    "Auto-dismiss toast",
                                    "Closes itself automatically when the bottom progress bar finishes.",
                                    cx,
                                );
                            }),
                        )),
                ),
        )
        .child(
            SimpleGrid::new()
                .cols(3)
                .spacing(10.0)
                .children(cards)
                .build(1024.0),
        )
}
