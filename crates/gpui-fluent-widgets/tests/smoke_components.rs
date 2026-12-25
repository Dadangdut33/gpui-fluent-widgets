use chrono::NaiveDate;
use gpui::{
    AppContext, AssetSource, Context, IntoElement, ParentElement, Render, ScrollHandle,
    SharedString, Styled, TestAppContext, Window, div, px, rgb, rgba,
};
use gpui_fluent_widgets::prelude::*;

struct SmokeView {
    input: gpui::Entity<FluentTextInput>,
    notes: gpui::Entity<FluentTextInput>,
    pin: gpui::Entity<FluentPinInput>,
    spin: gpui::Entity<FluentSpinBox>,
    code_view: gpui::Entity<FluentCodeView>,
    data_table: gpui::Entity<FluentDataTable>,
    scroll: ScrollHandle,
    vlist_handle: gpui::UniformListScrollHandle,
}

impl Render for SmokeView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mut root = div().size_full().flex().flex_col().gap(px(8.0));
        for skin in [FluentSkinSet::DefaultDark, FluentSkinSet::DefaultLight] {
            let t = FluentTheme::from_skin(skin.skin());
            let sid = skin.skin().id;
            let mut mgr = InfoBarManager::new();
            mgr.push(InfoBarSeverity::Info, "Queued", "Toast entry", None);
            let nav_items = [
                NavigationItem::new("home", "Home", "home").position(NavigationItemPosition::Top),
                NavigationItem::new("settings", "Settings", "settings")
                    .position(NavigationItemPosition::Bottom)
                    .badge("2"),
            ];
            let tree = [TreeNode {
                id: "r".into(),
                label: "Root".into(),
                icon: Some("folder"),
                children: vec![TreeNode {
                    id: "c".into(),
                    label: "Child".into(),
                    icon: None,
                    children: vec![],
                }],
            }];
            let list_items = [ListItem {
                id: "1".into(),
                title: "One".into(),
                subtitle: None,
                icon: None,
            }];
            let gallery_items = [
                GalleryItem::poster("g1", "One", Some("Sub".into()), "image", rgb(0x22d3ee), 0.8)
                    .with_tag("New"),
                GalleryItem::poster("g2", "Two", None, "camera", rgb(0x4ade80), 1.1),
            ];
            let d = div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(title_label(t, "Smoke"))
                .child(fluent_title_bar_with_controls(
                    t,
                    Some("sparkles"),
                    "Title",
                    None,
                ))
                .child(fluent_frameless_window(
                    t,
                    false,
                    fluent_frameless_title_bar(
                        t,
                        false,
                        FluentTitleBarConfig::new("Demo")
                            .with_icon("sparkles")
                            .with_subtitle("v0.1.0")
                            .with_back_button(true, true),
                        None,
                        None,
                    ),
                    Some(
                        navigation_panel_frameless(
                            t,
                            "npf",
                            NavigationDisplayMode::Compact,
                            &nav_items,
                            "home",
                            &[],
                            None,
                            |_, _, _| {},
                            |_, _, _| {},
                            |_, _, _| {},
                        )
                        .into_any_element(),
                    ),
                    div().child("Frameless Body"),
                    Some(div().child("Status").into_any_element()),
                ))
                .child(push_button(
                    t,
                    SharedString::from(format!("b-{sid}")),
                    "OK",
                    ButtonVariant::Primary,
                    |_, _, _| {},
                ))
                .child(dropdown_tool_button(
                    t,
                    SharedString::from(format!("ddt-{sid}")),
                    "plus",
                    false,
                    |_, _, _| {},
                ))
                .child(split_tool_button(
                    t,
                    SharedString::from(format!("stm-{sid}")),
                    SharedString::from(format!("std-{sid}")),
                    "save",
                    true,
                    |_, _, _| {},
                    |_, _, _| {},
                ))
                .child(pill_tool_button(
                    t,
                    SharedString::from(format!("pt-{sid}")),
                    "star",
                    true,
                    |_, _, _| {},
                ))
                .child(switch_button(
                    t,
                    SharedString::from(format!("sw-{sid}")),
                    true,
                    "On",
                    "Off",
                    IndicatorPosition::Left,
                    |_, _, _| {},
                ))
                .child(checkbox_state(
                    t,
                    CheckBoxState::PartiallyChecked,
                    false,
                    "Partial",
                ))
                .child(radio_button(
                    t,
                    SharedString::from(format!("rb-{sid}")),
                    true,
                    "Radio",
                    |_, _, _| {},
                ))
                .child(progress_button(
                    t,
                    SharedString::from(format!("pb-{sid}")),
                    "50%",
                    0.5,
                    true,
                    |_, _, _| {},
                ))
                .child(range_slider(
                    SharedString::from(format!("rs-{sid}")),
                    t,
                    0.2,
                    0.8,
                    |_, _, _| {},
                ))
                .child(vertical_slider(
                    SharedString::from(format!("vs-{sid}")),
                    t,
                    0.6,
                    80.0,
                    true,
                    |_, _, _| {},
                ))
                .child(spin_box(t, "sp", 10, 0, 100, 1, false, |_, _, _| {}))
                .child(editable_spin_box(
                    t,
                    "esp",
                    div().child("10"),
                    10,
                    0,
                    100,
                    1,
                    |_, _, _| {},
                ))
                .child(spin_flyout_view(t, "spfv", &[1, 5, 10], |_, _, _| {}))
                .child(double_spin_box(
                    t,
                    "dsp",
                    1.5,
                    0.0,
                    5.0,
                    0.5,
                    1,
                    true,
                    |_, _, _| {},
                ))
                .child(completer_menu(
                    t,
                    "cm",
                    &["alpha".into(), "beta".into()],
                    Some(0),
                    |_, _, _| {},
                ))
                .child(line_edit_menu(t, "lem", true, |_, _, _| {}))
                .child(info_bar(t, InfoBarSeverity::Success, "OK", "Ready", None))
                .child(info_bar_overlay(
                    t,
                    &mgr,
                    InfoBarPosition::TopRight,
                    |_, _, _| {},
                ))
                .child(info_badge_overlay(
                    div().child("Icon"),
                    info_badge(t, InfoBadgeLevel::Attention, "3"),
                    InfoBadgePosition::TopRight,
                ))
                .child(dot_info_badge(t, InfoBadgeLevel::Warning, 8.0))
                .child(icon_info_badge(t, InfoBadgeLevel::Info, "check", 20.0))
                .child(progress_bar(t, 0.4, 5.0, false))
                .child(indeterminate_progress_bar(t, 0.2, 4.0))
                .child(progress_ring(t, 0.7, 48.0, 4.0))
                .child(indeterminate_progress_ring(t, 0.3, 36.0, 4.0))
                .child(state_tool_tip(t, "Task", "Running", false, None))
                .child(state_tool_tip_with_progress(
                    t,
                    "stt-det",
                    "Uploading",
                    "Halfway there",
                    Some(0.5),
                    false,
                    None,
                ))
                .child(navigation_panel_with_options(
                    t,
                    "np-opt",
                    NavigationDisplayMode::Compact,
                    &nav_items,
                    "home",
                    &[],
                    None,
                    NavigationPanelOptions::new()
                        .frameless()
                        .scrollable(false)
                        .smooth_scroll(Some(false)),
                    |_, _, _| {},
                    |_, _, _| {},
                    |_, _, _| {},
                ))
                .child(navigation_submenu_popup(
                    t,
                    "nsp",
                    &NavigationItem::new("grp", "Group", "grid")
                        .children(vec![NavigationItem::new("child-1", "Child 1", "file")]),
                    "child-1",
                    |_, _, _| {},
                ))
                .child(navigation_panel(
                    t,
                    "np",
                    NavigationDisplayMode::Expand,
                    &nav_items,
                    "home",
                    &[],
                    Some(("User", "Dev")),
                    |_, _, _| {},
                    |_, _, _| {},
                    |_, _, _| {},
                ))
                .child(navigation_flyout_menu(
                    t,
                    "nfm",
                    "More",
                    &[("a", "Alpha")],
                    "a",
                    |_, _, _| {},
                ))
                .child(pivot_bar(
                    t,
                    "smoke-pivot",
                    &[
                        PivotItem::new("a", "Overview").with_icon("home"),
                        PivotItem::new("b", "Details").with_badge("3"),
                    ],
                    "a",
                    |_, _, _| {},
                ))
                .child(breadcrumb_bar(t, "bc", &["Home", "Docs"], |_, _, _| {}))
                .child(breadcrumb_bar_elided(
                    t,
                    "bce",
                    &["Home", "A", "B", "C", "End"],
                    3,
                    |_, _, _| {},
                    |_, _, _| {},
                ))
                .child(segmented_widget(
                    t,
                    "seg",
                    &[("a", "A", None), ("b", "B", None)],
                    "a",
                    |_, _, _| {},
                ))
                .child(segmented_tool_widget(
                    t,
                    "segt",
                    &[("a", "home"), ("b", "settings")],
                    "a",
                    true,
                    |_, _, _| {},
                ))
                .child(stacked_widget(
                    0.8,
                    StackedTransition::PopUp,
                    div().child("Page"),
                ))
                .child(command_bar_view(
                    t,
                    "cmd",
                    &[CommandItem {
                        id: "x".into(),
                        label: "Run".into(),
                        icon: "play",
                        primary: true,
                    }],
                    &[MenuAction::item("m", "More").with_submenu(true)],
                    true,
                    |_, _, _| {},
                ))
                .child(round_menu_with_submenus(
                    t,
                    "rms",
                    &[MenuAction::item("p", "Parent")
                        .with_children(vec![MenuAction::item("ch", "Child")])],
                    Some("p"),
                    |_, _, _| {},
                ))
                .child(acrylic_menu(
                    t,
                    "am",
                    &[MenuAction::item("a", "Copy").checkable(true, MenuIndicatorType::Check)],
                    |_, _, _| {},
                ))
                .child(acrylic_tool_tip(t, "Glass tooltip"))
                .child(teaching_tip_view(
                    t,
                    Some("sparkles"),
                    "Tip",
                    "Drawn tail",
                    TeachingTipTailPosition::Top,
                    None,
                ))
                .child(teaching_tip_view_rich(
                    t,
                    Some("sparkles"),
                    Some("STEP 1".into()),
                    "Guided Tour",
                    "Rich onboarding callout",
                    TeachingTipTailPosition::Bottom,
                    Some(("Next".into(), Box::new(|_, _, _| {}))),
                    Some(Box::new(|_, _, _| {})),
                ))
                .child(color_dialog_with_alpha(
                    t,
                    rgba(0x22d3eecc),
                    None,
                    |_, _, _| {},
                ))
                .child(calendar_drilldown_view(
                    t,
                    "cdv",
                    CalendarViewMode::Day,
                    2026,
                    12,
                    NaiveDate::from_ymd_opt(2026, 12, 25).unwrap(),
                    |_, _, _| {},
                    |_, _, _| {},
                    |_, _, _| {},
                ))
                .child(cycle_list_widget(
                    t,
                    "cl",
                    &["01".into(), "02".into(), "03".into()],
                    1,
                    |_, _, _| {},
                ))
                .child(date_time_edit(
                    t,
                    SharedString::from(format!("dte-{sid}")),
                    "2026-12-25",
                    "calendar",
                    false,
                    |_, _, _| {},
                ))
                .child(date_picker_row(
                    t,
                    "dp",
                    NaiveDate::from_ymd_opt(2026, 12, 25).unwrap(),
                    |_, _, _| {},
                ))
                .child(time_picker_row(t, "tp", 14, 5, true, |_, _, _| {}))
                .child(time_picker_trigger(
                    t,
                    SharedString::from(format!("tpt-{sid}")),
                    14,
                    30,
                    true,
                    |_, _, _| {},
                ))
                .child(time_picker_panel(
                    t,
                    "tpp",
                    14,
                    30,
                    true,
                    |_, _, _| {},
                    |_, _, _| {},
                    |_, _, _| {},
                ))
                .child(picker_panel(
                    t,
                    vec![div().child("Col").into_any_element()],
                    |_, _, _| {},
                    |_, _, _| {},
                ))
                .child(virtualized_list_view(
                    t,
                    "vlv",
                    &list_items,
                    32.0,
                    0.0,
                    120.0,
                    Some("1"),
                    |_, _, _| {},
                ))
                .child(image_gallery_grid(
                    t,
                    "igg",
                    &gallery_items,
                    2,
                    80.0,
                    Some("g1"),
                    |_, _, _| {},
                ))
                .child(masonry_gallery(
                    t,
                    "mg",
                    &gallery_items,
                    2,
                    80.0,
                    Some("g1"),
                    |_, _, _| {},
                ))
                .child(image_carousel(
                    t,
                    "ic",
                    &gallery_items,
                    0,
                    120.0,
                    |_, _, _| {},
                    |_, _, _| {},
                ))
                .child(thumbnail_strip(t, "ths", &gallery_items, 0, |_, _, _| {}))
                .child(image_lightbox(
                    t,
                    "ilb",
                    &gallery_items,
                    0,
                    100,
                    |_, _, _| {},
                    |_, _, _| {},
                    |_, _, _| {},
                ))
                .child(image_comparison_slider(
                    t,
                    SharedString::from(format!("cmp-{sid}")),
                    &gallery_items[0],
                    &gallery_items[1],
                    0.5,
                    100.0,
                    |_, _, _| {},
                ))
                .child(image_magnifier(
                    t,
                    SharedString::from(format!("mag-{sid}")),
                    &gallery_items[0],
                    100.0,
                    2.0,
                    (0.5, 0.5),
                    |_, _, _| {},
                ))
                .child(anchored_popover(
                    div().child("Trigger"),
                    true,
                    PopoverPlacement::BottomStart,
                    4.0,
                    flyout_view_closable(t, Some("info"), "Pop", "Floating", None, None),
                ))
                .child(popover_backdrop(
                    SharedString::from(format!("pb-{sid}")),
                    |_, _, _| {},
                ))
                .child(round_push_button(
                    t,
                    SharedString::from(format!("rp-{sid}")),
                    Some("sparkles"),
                    "Round",
                    ButtonVariant::Primary,
                    |_, _, _| {},
                ))
                .child(round_tool_button(
                    t,
                    SharedString::from(format!("rt-{sid}")),
                    "heart",
                    ButtonVariant::Filled,
                    30.0,
                    |_, _, _| {},
                ))
                .child(chip(
                    t,
                    SharedString::from(format!("chp-{sid}")),
                    "Chip",
                    true,
                    Some("filter"),
                    |_, _, _| {},
                ))
                .child(tag(
                    t,
                    SharedString::from(format!("tg-{sid}")),
                    "Tag",
                    t.accent,
                    None,
                ))
                .child(subtitle_checkbox(
                    t,
                    SharedString::from(format!("scb-{sid}")),
                    true,
                    "Title",
                    "Subtitle",
                    |_, _, _| {},
                ))
                .child(subtitle_radio_button(
                    t,
                    SharedString::from(format!("srb-{sid}")),
                    true,
                    "Radio",
                    "Detail",
                    |_, _, _| {},
                ))
                .child(pin_box(t, "pin", "12", 4, false, |_, _, _| {}))
                .child(color_palette_popover(
                    t,
                    "cpal",
                    &[rgb(0x22d3ee), rgb(0xf97316)],
                    rgb(0x22d3ee),
                    |_, _, _| {},
                ))
                .child(audio_waveform_widget(t, &[0.3, 0.7, 0.5, 0.9], 0.5, 36.0))
                .child(tree_view_checkable(
                    t,
                    "tvc",
                    &tree,
                    &["r".into()],
                    &["c".into()],
                    |_, _, _| {},
                    |_, _, _| {},
                ))
                .child(sortable_table_view(
                    t,
                    "stv",
                    &["A", "B"],
                    &[vec!["1".into(), "2".into()]],
                    Some(0),
                    SortDirection::Asc,
                    |_, _, _| {},
                ))
                .child(vertical_flip_view(
                    t,
                    "vfv",
                    3,
                    0,
                    div().h(px(40.0)).child("S"),
                    |_, _, _| {},
                ))
                .child(volume_view(t, "vv", 0.5, false, |_, _, _| {}, |_, _, _| {}))
                .child(combo_box_setting_card(
                    t,
                    SharedString::from(format!("cbc-{sid}")),
                    "globe",
                    "Lang",
                    "Sub",
                    "English",
                    false,
                    |_, _, _| {},
                ))
                .child(folder_list_setting_card(
                    t,
                    "flsc",
                    "folder",
                    "Dirs",
                    "Sub",
                    true,
                    &["C:/tmp".into()],
                    |_, _, _| {},
                    |_, _, _| {},
                    |_, _, _| {},
                ))
                .child(custom_color_setting_card(
                    t,
                    "ccsc",
                    "palette",
                    "Accent",
                    "Sub",
                    true,
                    t.accent,
                    |_, _, _| {},
                    |_, _, _| {},
                ))
                .child(custom_skin_card(
                    t,
                    SharedString::from(format!("csc-{sid}")),
                    "New Skin",
                    |_, _, _| {},
                ))
                .child(acrylic_flyout(t, div().child("Glass")))
                .child(bar_chart(
                    t,
                    "Bars",
                    &[ChartPoint {
                        label: "A".into(),
                        value: 10.0,
                        color: None,
                    }],
                    80.0,
                ))
                .child(line_chart(t, "Line", vec![1.0, 2.0, 3.0], 80.0))
                .child(donut_chart(
                    t,
                    "Donut",
                    &[
                        ChartPoint {
                            label: "A".into(),
                            value: 3.0,
                            color: None,
                        },
                        ChartPoint {
                            label: "B".into(),
                            value: 7.0,
                            color: None,
                        },
                    ],
                    80.0,
                ))
                .child(gauge_chart(t, "Gauge", 0.75, "75%", 120.0))
                .child(scatter_chart(t, "Scatter", &[(1.0, 2.0), (3.0, 4.0)], 80.0))
                .child(radar_chart(
                    t,
                    "Radar",
                    &[
                        ChartPoint {
                            label: "A".into(),
                            value: 0.8,
                            color: None,
                        },
                        ChartPoint {
                            label: "B".into(),
                            value: 0.6,
                            color: None,
                        },
                        ChartPoint {
                            label: "C".into(),
                            value: 0.9,
                            color: None,
                        },
                    ],
                    90.0,
                ))
                .child(segmented_breakdown_bar(
                    t,
                    "Split",
                    &[ChartPoint {
                        label: "X".into(),
                        value: 4.0,
                        color: None,
                    }],
                ))
                .child(chat_message_bubble_with_copy(
                    t,
                    SharedString::from(format!("cp-{sid}")),
                    &ChatMessage {
                        role: ChatRole::Assistant,
                        sender: "Bot".into(),
                        content: "Hi".into(),
                        code_block: Some("x = 1".into()),
                        streaming: true,
                    },
                    |_, _, _| {},
                ))
                .child(self.input.clone())
                .child(self.notes.clone())
                .child(self.pin.clone())
                .child(self.spin.clone())
                .child(self.code_view.clone())
                .child(self.data_table.clone())
                // Layout primitives + Splitter
                .child(
                    Center::new()
                        .h(px(40.0))
                        .child(div().child("Centered"))
                        .build(),
                )
                .child(
                    flex_layout()
                        .direction(FlexDir::Row)
                        .gap(SpacingSize::Sm)
                        .child(div().child("F1"))
                        .child(space_w(SpacingSize::Md))
                        .child(div().child("F2"))
                        .build(),
                )
                .child(
                    group_layout()
                        .grow(true)
                        .gap(SpacingSize::Sm)
                        .child(div().child("G1"))
                        .child(div().child("G2"))
                        .build(),
                )
                .child(
                    stack()
                        .gap(SpacingSize::Xs)
                        .child(div().child("S1"))
                        .child(space_h(SpacingSize::Sm))
                        .child(div().child("S2"))
                        .build(),
                )
                .child(fluent_splitter(
                    t,
                    "smk-spl",
                    &SplitterState::new(vec![
                        SplitterPaneSpec::new(40.0, 15.0, 75.0).collapsible(true),
                        SplitterPaneSpec::new(60.0, 25.0, 85.0),
                    ]),
                    SplitterConfig::default(),
                    vec![
                        div().child("Pane A").into_any_element(),
                        div().child("Pane B").into_any_element(),
                    ],
                    |_, _, _, _, _| {},
                    |_, _, _| {},
                ))
                // Combobox family (Pill, PillsInput, Select, Autocomplete, MultiSelect, TagsInput, Cascader, TreeSelect)
                .child(pill_group(
                    4.0,
                    vec![
                        fluent_pill(
                            t,
                            SharedString::from(format!("pl-{sid}")),
                            "Rust",
                            PillSize::Sm,
                            PillVariant::Subtle,
                            false,
                            true,
                            Some(Box::new(|_, _, _| {})),
                        )
                        .into_any_element(),
                    ],
                ))
                .child(pills_input(
                    t,
                    "smk-pi",
                    &PillsInputConfig::new(),
                    vec![],
                    Some(div().child("inline").into_any_element()),
                    None,
                    None,
                    None,
                ))
                .child(fluent_select_trigger(
                    t,
                    SharedString::from(format!("sel-{sid}")),
                    Some("Rust"),
                    &SelectConfig::default(),
                    false,
                    |_, _, _| {},
                    None,
                ))
                .child(fluent_autocomplete(
                    t,
                    SharedString::from(format!("ac-{sid}")),
                    div().child("Rust"),
                    true,
                    false,
                    &AutocompleteConfig::default(),
                    None,
                ))
                .child(fluent_cascader_trigger(
                    t,
                    SharedString::from(format!("casc-{sid}")),
                    &[CascaderNode::branch(
                        "a",
                        "Asia",
                        vec![CascaderNode::leaf("jp", "Japan")],
                    )],
                    &CascaderState::new(),
                    &CascaderConfig::default(),
                    false,
                    |_, _, _| {},
                    None,
                ))
                .child(fluent_tree_select_trigger(
                    t,
                    "smk-ts",
                    &[TreeSelectNode::leaf("x", "Node X")],
                    &TreeSelectState::new(),
                    &TreeSelectConfig::default(),
                    false,
                    |_, _, _| {},
                    |_, _, _| {},
                    None,
                ))
                // Overlays: LoadingOverlay, Popover, Tooltip
                .child(loading_overlay_host(
                    t,
                    "smk-lo",
                    &LoadingOverlayConfig {
                        visible: true,
                        loader_variant: LoaderVariant::Dots,
                        label: Some("Busy".into()),
                        ..Default::default()
                    },
                    div().h(px(60.0)).child("Target"),
                ))
                .child(fluent_popover_surface(
                    t,
                    &PopoverConfig::default(),
                    div().child("Popover body"),
                ))
                .child(fluent_tooltip_host(
                    t,
                    SharedString::from(format!("tt-{sid}")),
                    &TooltipConfig::new("Tooltip")
                        .shortcut("Ctrl+K")
                        .opened(Some(true)),
                    div().child("Tip Target"),
                ))
                .child(
                    SimpleGrid::new()
                        .cols(ResponsiveValue::fixed(1).md(2).lg(3))
                        .spacing(10.0)
                        .child(div().child("A"))
                        .child(div().child("B"))
                        .child(div().child("C"))
                        .build(960.0),
                )
                .child(
                    Grid::new()
                        .columns(12)
                        .gutter(12.0)
                        .grow(true)
                        .col(GridCol::new(div().child("C1")).span_cols(4))
                        .col(GridCol::new(div().child("C2")).span_cols(4).offset(2))
                        .col(GridCol::new(div().child("C3")).span_auto())
                        .build(960.0),
                )
                .child(searchable_combo_box_trigger(
                    t,
                    SharedString::from(format!("scb-{sid}")),
                    "Rust",
                    false,
                    |_, _, _| {},
                ))
                .child(animated_stacked_widget(
                    t,
                    SharedString::from(format!("astk-{sid}")),
                    StackedTransition::DrillIn,
                    div().child("Animated Page"),
                ))
                .child(indeterminate_progress_bar_animated(
                    t,
                    SharedString::from(format!("ipba-{sid}")),
                    true,
                    5.0,
                ))
                .child(indeterminate_progress_ring_animated(
                    t,
                    SharedString::from(format!("ipra-{sid}")),
                    true,
                    40.0,
                    4.0,
                ))
                .child(scrollable_virtualized_list(
                    t,
                    SharedString::from(format!("svl-{sid}")),
                    std::sync::Arc::from(list_items.to_vec()),
                    &self.vlist_handle,
                    120.0,
                    Some("1".into()),
                    |_, _, _| {},
                ))
                .child(audio_waveform_interactive(
                    t,
                    SharedString::from(format!("awf-{sid}")),
                    &[0.2, 0.6, 0.9, 0.4],
                    0.5,
                    40.0,
                    |_, _, _| {},
                ))
                .child(scroll_area(
                    t,
                    SharedString::from(format!("sc-{sid}")),
                    &self.scroll,
                    div().child("ok"),
                ));
            root = root.child(d);
        }
        root
    }
}

#[test]
fn helpers_and_lucide_assets_work() {
    let c = parse_hex_color("#0078D4", rgb(0));
    assert_eq!(format_hex(c, false), "#0078D4");
    let hsv = rgb_to_hsv(c);
    let back = hsv_to_rgb(hsv);
    assert!((back.b - c.b).abs() < 0.02);

    let mut router = Router::new();
    router.set_default("main", "home");
    router.push("main", "settings");
    assert!(router.can_pop());
    assert_eq!(router.pop().unwrap().route_key, "home");
    assert!(router.can_forward());
    assert_eq!(router.forward().unwrap().route_key, "settings");

    let wrapped = TextWrap::wrap("hello world fluent widgets", 12);
    assert!(wrapped.contains('\n'));

    let mut mgr = InfoBarManager::new();
    let id = mgr.push_default(InfoBarSeverity::Success, "Done", "Saved");
    assert_eq!(mgr.items().len(), 1);
    assert!(mgr.has_active_timers());
    assert!(mgr.items()[0].show_progress);
    assert!(
        mgr.items()[0]
            .remaining_fraction(std::time::Instant::now())
            .is_some()
    );
    mgr.dismiss(id);
    assert!(mgr.items().is_empty());

    // Splitter drag & collapse math
    let mut spl = SplitterState::new(vec![
        SplitterPaneSpec::new(40.0, 15.0, 80.0).collapsible(true),
        SplitterPaneSpec::new(60.0, 20.0, 85.0),
    ]);
    spl.apply_drag(0, (40.0, 60.0), 10.0);
    assert!((spl.sizes_pct[0] - 50.0).abs() < 0.01);
    spl.toggle_collapse(0);
    assert!(spl.collapsed[0] && spl.sizes_pct[0] == 0.0);
    spl.toggle_collapse(0);
    assert!(!spl.collapsed[0] && spl.sizes_pct[0] > 0.0);

    // Global toast defaults on FluentTheme + per-toast position override
    let themed = FluentTheme::dark()
        .with_toast_position(InfoBarPosition::BottomLeft)
        .with_toast_duration(Some(3500))
        .with_toast_progress(true);
    assert_eq!(themed.toast.position, InfoBarPosition::BottomLeft);
    assert_eq!(themed.toast.duration_ms, Some(3500));
    let mut tmgr = InfoBarManager::new();
    let tid = tmgr.push_with_theme(
        themed,
        InfoBarSeverity::Info,
        "Global",
        "Uses theme toast defaults",
        Some(InfoBarPosition::TopLeft),
    );
    assert_eq!(tmgr.items()[0].position, Some(InfoBarPosition::TopLeft));
    tmgr.dismiss(tid);

    // SpinBox numeric + comma decimal parsing
    assert_eq!(parse_spin_number("12.5", true), Some(12.5));
    assert_eq!(parse_spin_number("12,5", true), Some(12.5));
    assert_eq!(parse_spin_number("12,5", false), None);
    assert_eq!(parse_spin_number("-3,75", true), Some(-3.75));
    assert_eq!(parse_spin_number("abc", true), None);

    let mut scroll = SmoothScrollEngine::new(SmoothMode::Quadratic);
    scroll.push_delta(120.0, 0.0, 500.0);
    let (pos, moving) = scroll.step(1.0);
    assert!(pos > 0.0 && moving);

    let dom = DominantColor::from_rgba_pixels(&[34, 211, 238, 255, 34, 211, 238, 255, 0, 0, 0, 0]);
    assert!(dom.is_some());

    let d = NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
    assert_eq!(DateFormat::Ymd.format(d), "2026-12-25");
    assert_eq!(DateFormat::Mdy.format(d), "12/25/2026");
    assert_eq!(DateFormat::Dmy.format(d), "25/12/2026");
    assert_eq!(DateFormat::ZhYmd.format(d), "2026年12月25日");

    assert_eq!(days_in_month(2024, 2), 29);
    assert_eq!(days_in_month(2026, 2), 28);
    assert_eq!(days_in_month(2026, 12), 31);
    let jan31 = NaiveDate::from_ymd_opt(2026, 1, 31).unwrap();
    assert_eq!(
        shift_date(jan31, 0, 1, 0),
        NaiveDate::from_ymd_opt(2026, 2, 28).unwrap()
    );

    let filtered = filter_dropdown_options(&[("rs", "Rust"), ("py", "Python")], "ru", "rs");
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].0, "rs");
    assert!(filtered[0].2);

    let rv = ResponsiveValue::fixed(1usize).sm(2).md(3).lg(4).xl(6);
    assert_eq!(rv.resolve(400.0), 1);
    assert_eq!(rv.resolve(600.0), 2);
    assert_eq!(rv.resolve(800.0), 3);
    assert_eq!(rv.resolve(1024.0), 4);
    assert_eq!(rv.resolve(1400.0), 6);

    assert!(FluentTheme::dark().motion.is_enabled());
    assert!(!FluentTheme::dark().without_animations().motion.is_enabled());

    // Global smooth scroll config & per-component overrides
    let t_scroll = FluentTheme::dark();
    assert!(t_scroll.scroll.resolved_smooth(None));
    assert!(!t_scroll.scroll.resolved_smooth(Some(false)));
    assert!(
        !t_scroll
            .with_smooth_scroll(false)
            .scroll
            .resolved_smooth(None)
    );
    assert!(
        t_scroll
            .with_smooth_scroll(false)
            .scroll
            .resolved_smooth(Some(true))
    );
    assert!(
        !t_scroll
            .with_scroll_mode(SmoothMode::NoSmooth)
            .scroll
            .resolved_smooth(Some(true))
    );

    // TeachingTip tail <-> popover placement pairing
    assert_eq!(
        TeachingTipTailPosition::Top.recommended_placement(),
        PopoverPlacement::Bottom
    );
    assert_eq!(
        TeachingTipTailPosition::Bottom.recommended_placement(),
        PopoverPlacement::Top
    );
    assert_eq!(
        TeachingTipTailPosition::Left.recommended_placement(),
        PopoverPlacement::Right
    );
    assert_eq!(
        TeachingTipTailPosition::Right.recommended_placement(),
        PopoverPlacement::Left
    );
    assert_eq!(
        TeachingTipTailPosition::None.recommended_placement(),
        PopoverPlacement::BottomStart
    );

    // TooltipConfig defaults to component-anchored (`follow_cursor == false`)
    let tip_cfg = TooltipConfig::new("Copy").position(ToolTipPosition::Bottom);
    assert!(!tip_cfg.follow_cursor);
    assert!(tip_cfg.follow_cursor(true).follow_cursor);

    // MaxFps defaults to FollowMonitor and never hard-locks to 120fps
    assert_eq!(FluentTheme::dark().motion.max_fps, MaxFps::FollowMonitor);
    assert!(detect_monitor_refresh_hz() >= 24);
    assert_eq!(MaxFps::Custom(144).resolved_hz(), Some(144));
    assert_eq!(MaxFps::Uncapped.resolved_hz(), None);

    // Versioning exports
    assert_eq!(version(), VERSION);
    let vinfo = version_info();
    assert_eq!(vinfo.as_str(), VERSION);
    assert_eq!(
        format!("{}.{}.{}", vinfo.major, vinfo.minor, vinfo.patch),
        "0.1.0"
    );

    // WindowBackdrop mapping & translucent chrome/canvas surface blending
    for mat in WindowBackdrop::ALL {
        let th = FluentTheme::dark().with_backdrop(mat);
        let _ = mat.to_gpui_appearance();
        if mat.is_translucent() {
            assert!(th.chrome_bg().a < 1.0);
            assert!(th.canvas_bg().a < 1.0);
        } else {
            assert_eq!(th.chrome_bg().a, 1.0);
            assert_eq!(th.canvas_bg().a, 1.0);
        }
    }

    // PopoverWidth resolves Trigger, Auto, Fixed Px, and MatchAnchor (reference another component)
    let anchors = PopupAnchorRegistry::new();
    anchors.record(
        "combo",
        gpui::Bounds::new(
            gpui::point(px(0.0), px(0.0)),
            gpui::size(px(280.0), px(32.0)),
        ),
    );
    anchors.record(
        "wide-panel",
        gpui::Bounds::new(
            gpui::point(px(0.0), px(0.0)),
            gpui::size(px(520.0), px(80.0)),
        ),
    );
    assert_eq!(
        PopoverWidth::Target.resolve(&anchors, "combo", 200.0),
        (280.0, false)
    );
    assert_eq!(
        PopoverWidth::Auto.resolve(&anchors, "combo", 200.0),
        (200.0, true)
    );
    assert_eq!(
        PopoverWidth::Px(440.0).resolve(&anchors, "combo", 200.0),
        (440.0, false)
    );
    assert_eq!(
        PopoverWidth::match_anchor("wide-panel", 300.0).resolve(&anchors, "combo", 200.0),
        (520.0, false)
    );

    let opts = fluent_frameless_window_options(
        "Test",
        gpui::WindowBounds::Windowed(gpui::Bounds::new(
            gpui::point(px(0.0), px(0.0)),
            gpui::size(px(800.0), px(600.0)),
        )),
        None,
    );
    assert!(
        opts.titlebar
            .as_ref()
            .is_some_and(|tb| tb.appears_transparent)
    );

    let assets = FluentAssets;
    for icon in [
        FluentIcon::Home,
        FluentIcon::Settings,
        FluentIcon::Chart,
        FluentIcon::Sparkles,
        FluentIcon::History,
        FluentIcon::AlertTriangle,
        FluentIcon::Wifi,
        FluentIcon::Bluetooth,
        FluentIcon::QrCode,
        FluentIcon::Plane,
    ] {
        let path = format!("icons/{}.svg", icon.name());
        let bytes = assets.load(&path).unwrap();
        assert!(bytes.is_some(), "missing {path}");
    }
    // Direct Lucide name passthrough works too.
    assert!(assets.load("icons/activity.svg").unwrap().is_some());
}

#[gpui::test]
fn render_all_widgets_dark_and_light(cx: &mut TestAppContext) {
    let _ = cx.add_window(|_win, cx| {
        let input = cx.new(|cx| FluentTextInput::new("hello", "Hint", false, cx));
        let notes = cx.new(|cx| {
            FluentTextInput::new_multiline_resizable("a\nb", "Notes", 80.0, 56.0, 200.0, false, cx)
        });
        let pin = cx.new(|cx| {
            FluentPinInput::new(6, false, cx)
                .with_alphanumeric(true)
                .with_initial("A1B2")
        });
        let t = FluentTheme::dark();
        let spin = cx.new(|cx| {
            FluentSpinBox::new(12.5, -10.0, 100.0, 0.5, t, cx)
                .with_decimals(2)
                .with_wheel_mode(SpinWheelMode::Always)
                .with_keyboard_input(true)
                .with_comma_decimal(true)
        });
        let code_view = cx.new(|cx| FluentCodeView::new("let x = 42;", t, cx));
        let data_table = cx.new(|cx| {
            FluentDataTable::new(
                t,
                vec![
                    DataTableColumn::new("name", "Name", 140.0).editable(true),
                    DataTableColumn::new("val", "Value", 100.0)
                        .kind(DataColumnKind::Number)
                        .aggregation(DataAggregation::Sum),
                ],
                vec![DataTableRow::new("r1", vec!["Alpha".into(), "42".into()])],
                cx,
            )
        });
        SmokeView {
            input,
            notes,
            pin,
            spin,
            code_view,
            data_table,
            scroll: ScrollHandle::new(),
            vlist_handle: gpui::UniformListScrollHandle::new(),
        }
    });
    cx.run_until_parked();
}
