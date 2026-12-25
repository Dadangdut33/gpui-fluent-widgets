use super::DemoApp;
use crate::cli::DemoCliArgs;
use crate::pages::combobox::demo_autocomplete_catalog;
use crate::pages::data_media::{build_sample_table_columns, build_sample_table_rows};
use crate::routes::ActivePopover;
use chrono::Datelike;
use gpui::*;
use gpui_fluent_widgets::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

fn load_jpeg(bytes: &[u8]) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Jpeg, bytes.to_vec()))
}

impl DemoApp {
    pub(crate) fn new(cli: DemoCliArgs, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let system_is_dark = system_theme_mode(window) == ThemeMode::Dark;
        let resolved_dark = match cli.initial_theme {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => system_is_dark,
        };
        let initial_skin = if resolved_dark {
            FluentSkinSet::DefaultDark
        } else {
            FluentSkinSet::DefaultLight
        };
        let t = FluentTheme::from_skin(initial_skin.skin()).with_backdrop(cli.initial_backdrop);
        apply_window_backdrop(window, t);

        let doc_code_view = cx.new(|cx| {
            FluentCodeView::new("// Select any component", t, cx)
                .with_title("live_preview.rs — drag to select, scroll, or Ctrl+C")
                .with_line_numbers(true)
                .with_max_height(240.0)
        });
        let doc_code_typical = cx.new(|cx| {
            FluentCodeView::new("// Typical usage example", t, cx)
                .with_title("typical_usage.rs — idiomatic app setup")
                .with_line_numbers(true)
                .with_max_height(260.0)
        });
        let standalone_code_view = cx.new(|cx| {
            FluentCodeView::new(
                r#"use gpui::*;
use gpui_fluent_widgets::prelude::*;

/// Syntax-highlighted, selectable Rust code viewer with X & Y scrollbars!
pub fn greet(name: &str, count: usize) -> String {
    let mut out = String::new();
    for i in 0..count {
        out.push_str(&format!("[{i}] Hello, {name}! This is a slightly longer line so you can test the horizontal Fluent scrollbar smoothly.\n"));
    }
    out
}

pub fn build_card(t: FluentTheme) -> Div {
    div()
        .p(px(16.0))
        .rounded(px(8.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .child("Fluent Design System")
}"#,
                t,
                cx,
            )
            .with_title("demo_snippet.rs — drag to select, Ctrl+C to copy")
            .with_line_numbers(true)
            .with_max_height(230.0)
        });

        let home_search = cx.new(|cx| {
            FluentTextInput::new(
                "",
                "Filter components (e.g. table, splitter, cascader)...",
                false,
                cx,
            )
            .with_bare(true)
            .with_theme(t)
        });
        let autocomplete_input = cx.new(|cx| {
            FluentTextInput::new(
                "",
                "Type to async search (e.g. Rust, Tokio, Serde)...",
                false,
                cx,
            )
            .with_bare(true)
            .with_theme(t)
        });
        let cb_popover_search = cx.new(|cx| {
            FluentTextInput::new("", "Search options...", false, cx)
                .with_bare(true)
                .with_theme(t)
        });
        let ms_search_input = cx.new(|cx| {
            FluentTextInput::new("", "Search or pick...", false, cx)
                .with_bare(true)
                .with_theme(t)
        });
        let select_search = cx.new(|cx| {
            FluentTextInput::new("", "Filter options...", false, cx)
                .with_bare(true)
                .with_theme(t)
        });
        let tags_field = cx.new(|cx| {
            FluentTextInput::new("", "Type tag + Enter or ','...", false, cx)
                .with_bare(true)
                .with_theme(t)
        });
        let tree_select_search = cx.new(|cx| {
            FluentTextInput::new("", "Filter tree nodes...", false, cx)
                .with_bare(true)
                .with_theme(t)
        });
        let search_input = cx.new(|cx| {
            FluentTextInput::new("", "Search workspace...", false, cx)
                .with_bare(true)
                .with_theme(t)
        });
        let password_input = cx.new(|cx| {
            FluentTextInput::new("fluent-gpui-2026", "Password", true, cx)
                .with_bare(true)
                .with_theme(t)
        });
        let notes_input = cx.new(|cx| {
            FluentTextInput::new_multiline_resizable(
                "Line one: edit or select text\nLine two: drag the bottom grip to resize",
                "Enter notes...",
                92.0,
                56.0,
                260.0,
                false,
                cx,
            )
            .with_theme(t)
        });
        let spin_box_entity = cx.new(|cx| {
            FluentSpinBox::new(12.5, -100.0, 1000.0, 0.5, t, cx)
                .with_decimals(2)
                .with_wheel_mode(SpinWheelMode::WhenFocused)
                .with_keyboard_input(true)
                .with_comma_decimal(true)
                .with_width(172.0)
        });
        let spin_int_entity = cx.new(|cx| {
            FluentSpinBox::new(24.0, 0.0, 500.0, 1.0, t, cx)
                .with_decimals(0)
                .with_wheel_mode(SpinWheelMode::WhenFocused)
                .with_keyboard_input(true)
                .with_suffix(" px")
                .with_width(156.0)
        });
        let pin_input = cx.new(|cx| FluentPinInput::new(6, false, cx).with_theme(t));
        let hex_input = cx.new(|cx| {
            FluentTextInput::new(format_hex(t.accent, false), "#rrggbb", false, cx).with_theme(t)
        });
        let chat_input = cx.new(|cx| {
            FluentTextInput::new("", "Send a message...", false, cx)
                .with_bare(true)
                .with_theme(t)
        });

        let data_table = cx.new(|cx| {
            FluentDataTable::new(
                t,
                build_sample_table_columns(),
                build_sample_table_rows(48),
                cx,
            )
        });

        let mut subs = Vec::new();

        // Sync system appearance
        subs.push(cx.observe_window_appearance(window, |this, win, cx| {
            this.system_is_dark = system_theme_mode(win) == ThemeMode::Dark;
            if this.theme_mode == ThemeMode::System {
                let next_t = this.theme();
                apply_window_backdrop(win, next_t);
                this.sync_theme_to_inputs(cx);
                cx.notify();
            }
        }));
        subs.push(cx.observe_window_bounds(window, |this, win, cx| {
            if this.popups.handle_parent_bounds_changed(win, cx) {
                cx.notify();
            }
        }));
        subs.push(cx.observe_window_activation(window, |this, win, cx| {
            if !win.is_window_active() && this.popups.handle_parent_deactivated(cx) {
                cx.notify();
            }
        }));

        // Home search & combobox search inputs live refresh
        subs.push(
            cx.subscribe(&home_search, |_this, _, _: &TextInputEvent, cx| {
                cx.notify();
            }),
        );
        subs.push(
            cx.subscribe(&cb_popover_search, |_this, _, _: &TextInputEvent, cx| {
                cx.notify();
            }),
        );
        subs.push(
            cx.subscribe(&select_search, |_this, _, _: &TextInputEvent, cx| {
                cx.notify();
            }),
        );
        subs.push(
            cx.subscribe(&tree_select_search, |_this, _, _: &TextInputEvent, cx| {
                cx.notify();
            }),
        );
        subs.push(
            cx.subscribe(&spin_box_entity, |this, _, ev: &SpinBoxEvent, cx| {
                let (SpinBoxEvent::Changed(v) | SpinBoxEvent::Submitted(v)) = ev;
                this.double_val = *v;
                cx.notify();
            }),
        );
        subs.push(
            cx.subscribe(&spin_int_entity, |this, _, ev: &SpinBoxEvent, cx| {
                let (SpinBoxEvent::Changed(v) | SpinBoxEvent::Submitted(v)) = ev;
                this.spin_val = v.round() as i64;
                cx.notify();
            }),
        );

        // MultiSelect inline search opens popup cleanly on focus or typing
        let ms_fh = ms_search_input.focus_handle(cx);
        subs.push(cx.on_focus_in(&ms_fh, window, |this, win, cx| {
            if !this.is_popover_open(ActivePopover::MultiSelect) {
                this.open_popover(ActivePopover::MultiSelect, win, cx);
            }
        }));
        let ent_ms = cx.entity().clone();
        subs.push(cx.subscribe_in(
            &ms_search_input,
            window,
            move |this, _, ev: &TextInputEvent, win, cx| {
                if let TextInputEvent::Changed(_) = ev {
                    if !this.is_popover_open(ActivePopover::MultiSelect) {
                        let ent = ent_ms.clone();
                        win.defer(cx, move |win, cx| {
                            ent.update(cx, |app, cx| {
                                app.open_popover(ActivePopover::MultiSelect, win, cx);
                            });
                        });
                    }
                    cx.notify();
                }
            },
        ));

        // Autocomplete with debounced async search (opens cleanly on focus & typing)
        let ac_fh = autocomplete_input.focus_handle(cx);
        subs.push(cx.on_focus_in(&ac_fh, window, |this, win, cx| {
            if !this.is_popover_open(ActivePopover::Autocomplete) {
                this.open_popover(ActivePopover::Autocomplete, win, cx);
            }
        }));
        let ent_ac = cx.entity().clone();
        subs.push(cx.subscribe_in(
            &autocomplete_input,
            window,
            move |this, _, ev: &TextInputEvent, win, cx| match ev {
                TextInputEvent::Changed(query) => {
                    if !this.is_popover_open(ActivePopover::Autocomplete) {
                        let ent = ent_ac.clone();
                        win.defer(cx, move |win, cx| {
                            ent.update(cx, |app, cx| {
                                app.open_popover(ActivePopover::Autocomplete, win, cx);
                            });
                        });
                    }
                    this.trigger_autocomplete_search(query.clone(), cx);
                }
                TextInputEvent::Submit(_) => {
                    this.close_popovers(cx);
                    cx.notify();
                }
            },
        ));

        // TagsInput split-character, Enter, & auto-open popup suggestions on focus or typing
        let tg_fh = tags_field.focus_handle(cx);
        subs.push(cx.on_focus_in(&tg_fh, window, |this, win, cx| {
            if !this.tags_cfg.disabled && !this.is_popover_open(ActivePopover::TagsInput) {
                this.open_popover(ActivePopover::TagsInput, win, cx);
            }
        }));
        let ent_tg = cx.entity().clone();
        subs.push(cx.subscribe_in(
            &tags_field,
            window,
            move |this, _, ev: &TextInputEvent, win, cx| match ev {
                TextInputEvent::Changed(txt) => {
                    if !this.is_popover_open(ActivePopover::TagsInput) {
                        let ent = ent_tg.clone();
                        win.defer(cx, move |win, cx| {
                            ent.update(cx, |app, cx| {
                                app.open_popover(ActivePopover::TagsInput, win, cx);
                            });
                        });
                    }
                    if txt.chars().any(|c| this.tags_cfg.split_chars.contains(&c)) {
                        let parts: Vec<String> = txt
                            .split(|c| this.tags_cfg.split_chars.contains(&c))
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        for p in parts {
                            this.add_tag_item(p);
                        }
                        this.tags_field.update(cx, |i, cx| i.set_value("", cx));
                    }
                    cx.notify();
                }
                TextInputEvent::Submit(txt) => {
                    let clean = txt.trim().to_string();
                    if !clean.is_empty() {
                        this.add_tag_item(clean);
                        this.tags_field.update(cx, |i, cx| i.set_value("", cx));
                    }
                    cx.notify();
                }
            },
        ));

        // Hex color sync
        subs.push(
            cx.subscribe(&hex_input, |this, _, ev: &TextInputEvent, cx| {
                let (TextInputEvent::Changed(s) | TextInputEvent::Submit(s)) = ev;
                this.picker_color = parse_hex_color(s, this.picker_color);
                cx.notify();
            }),
        );

        // Chat submit
        subs.push(
            cx.subscribe(&chat_input, |this, _, ev: &TextInputEvent, cx| {
                if let TextInputEvent::Submit(_) = ev {
                    this.send_chat_message(cx);
                }
            }),
        );

        // DataTable events -> auto-closing toasts!
        subs.push(
            cx.subscribe(&data_table, |this, _, ev: &DataTableEvent, cx| match ev {
                DataTableEvent::CellEdited {
                    row_id,
                    col_id,
                    new_value,
                } => {
                    this.push_toast(
                        InfoBarSeverity::Success,
                        "Cell updated",
                        format!("{row_id}.{col_id} = \"{new_value}\""),
                        cx,
                    );
                }
                DataTableEvent::Exported {
                    format, row_count, ..
                } => {
                    this.push_toast(
                        InfoBarSeverity::Info,
                        format!("Exported {format}"),
                        format!("Copied {row_count} rows to clipboard."),
                        cx,
                    );
                }
                DataTableEvent::RowsDeleted(ids) => {
                    this.push_toast(
                        InfoBarSeverity::Warning,
                        "Rows deleted",
                        format!("Removed {} row(s).", ids.len()),
                        cx,
                    );
                }
                DataTableEvent::RowAction { action, row_id } => {
                    this.push_toast(
                        InfoBarSeverity::Info,
                        "Row action",
                        format!("{action} on {row_id}"),
                        cx,
                    );
                }
                DataTableEvent::SelectionChanged(_) => {}
            }),
        );

        let avatar_photo = load_jpeg(include_bytes!("../../assets/images/avatar.jpg"));
        let gallery_items = vec![
            GalleryItem::poster(
                "g1",
                "Pebble Shore",
                Some("Coastal".into()),
                "image",
                rgb(0x2d4a5a),
                1.35,
            )
            .with_image(load_jpeg(include_bytes!(
                "../../assets/images/pebble_shore.jpg"
            ))),
            GalleryItem::poster(
                "g2",
                "Garden Cafe",
                Some("Editorial".into()),
                "image",
                rgb(0x4b3f35),
                0.85,
            )
            .with_image(load_jpeg(include_bytes!(
                "../../assets/images/garden_cafe.jpg"
            ))),
            GalleryItem::poster(
                "g3",
                "Monochrome Arch",
                Some("Architecture".into()),
                "image",
                rgb(0x3a3d42),
                1.15,
            )
            .with_image(load_jpeg(include_bytes!(
                "../../assets/images/monochrome_arch.jpg"
            ))),
            GalleryItem::poster(
                "g4",
                "Evening Clouds",
                Some("Sky".into()),
                "image",
                rgb(0x304568),
                1.45,
            )
            .with_image(load_jpeg(include_bytes!("../../assets/images/clouds.jpg"))),
            GalleryItem::poster(
                "g5",
                "Forest Canopy",
                Some("Nature".into()),
                "image",
                rgb(0x254434),
                0.9,
            )
            .with_image(load_jpeg(include_bytes!(
                "../../assets/images/forest_canopy.jpg"
            ))),
            GalleryItem::poster(
                "g6",
                "Night Bokeh",
                Some("Urban".into()),
                "image",
                rgb(0x4b2f4f),
                1.25,
            )
            .with_image(load_jpeg(include_bytes!("../../assets/images/bokeh.jpg"))),
        ];

        let vlist_items: Arc<[ListItem]> = (1..=500)
            .map(|i| ListItem {
                id: format!("item-{i}"),
                title: format!("Virtualized Item #{i:03}"),
                subtitle: Some(format!(
                    "Rendered lazily via GPUI uniform_list • batch {}",
                    (i - 1) / 25 + 1
                )),
                icon: Some(if i % 3 == 0 { "code" } else { "file" }),
            })
            .collect::<Vec<_>>()
            .into();

        let today = chrono::Local::now().date_naive();
        let mut tree_select_state = TreeSelectState::new();
        tree_select_state.expanded.insert("crates".into());
        tree_select_state.expanded.insert("gpui-fluent".into());
        tree_select_state.selected.push("data_table.rs".into());

        let mut cascader_state = CascaderState::new();
        cascader_state.active_path = vec!["asia".into(), "jp".into()];
        cascader_state.selected_path = vec!["asia".into(), "jp".into(), "tokyo".into()];

        let mut initial_expanded = vec![
            "grp-window".into(),
            "grp-layout".into(),
            "grp-combobox".into(),
            "grp-overlays".into(),
            "grp-data".into(),
        ];
        if let Some(gk) = cli.initial_page.group_key()
            && !initial_expanded.iter().any(|g| g == gk)
        {
            initial_expanded.push(gk.to_string());
        }

        let app = Self {
            page: cli.initial_page,
            nav_history: Vec::new(),
            doc_tabs: HashMap::new(),
            doc_code_view,
            doc_code_typical,
            standalone_code_view,
            code_demo_line_numbers: true,
            code_demo_scrollbars: true,
            code_demo_lang_key: "rust".into(),
            home_search,
            popups: PopupWindowManager::new(),
            popup_follow_window: false,
            nav_mode: NavigationDisplayMode::Expand,
            nav_expanded_groups: initial_expanded,
            sidebar_scrollable: true,
            sidebar_scroll: ScrollHandle::new(),
            collapsed_submenu_group: None,
            theme_mode: cli.initial_theme,
            system_is_dark,
            skin: initial_skin,
            window_backdrop: cli.initial_backdrop,
            custom_accent: None,
            use_custom_accent: false,
            motion_preset: AnimationPreset::Standard,
            max_fps: MaxFps::FollowMonitor,
            smooth_scroll_enabled: true,
            smooth_scroll_mode: SmoothMode::Quadratic,

            frame_show_back: true,
            frame_show_status_bar: true,
            frame_show_subtitle: true,
            frame_title_height: 38.0,

            center_inline: false,
            flex_dir: FlexDir::Row,
            flex_wrap: LayoutWrap::Wrap,
            flex_justify: LayoutJustify::Start,
            flex_align: LayoutAlign::Center,
            flex_gap: SpacingSize::Md,
            group_justify: LayoutJustify::Start,
            group_gap: SpacingSize::Md,
            group_grow: false,
            stack_align: LayoutAlign::Stretch,
            stack_justify: LayoutJustify::Start,
            stack_gap: SpacingSize::Md,
            space_h_size: SpacingSize::Lg,
            space_w_size: SpacingSize::Lg,
            simple_grid_cols: 3,
            simple_grid_spacing: 12.0,
            simple_grid_vspacing: 12.0,
            grid_gutter: 12.0,
            grid_grow: false,
            grid_justify: GridJustify::Start,
            grid_align: GridAlign::Stretch,
            grid_col1_span: 4,
            grid_col4_offset: 0,
            splitter_state: SplitterState::new(vec![
                SplitterPaneSpec::new(26.0, 14.0, 55.0).collapsible(true),
                SplitterPaneSpec::new(48.0, 20.0, 72.0),
                SplitterPaneSpec::new(26.0, 14.0, 55.0).collapsible(true),
            ]),
            splitter_cfg: SplitterConfig::default(),

            autocomplete_input,
            ac_cfg: AutocompleteConfig {
                async_mode: true,
                debounce_ms: 250,
                ..Default::default()
            },
            ac_async_results: demo_autocomplete_catalog(),
            ac_debounce_seq: 0,
            ac_search_count: 0,
            cascader_state,
            cascader_cfg: CascaderConfig::default(),
            cb_state: ComboboxState::new(),
            cb_prim_selected: "rust".into(),
            cb_rich_selected: "rust".into(),
            cb_check_pos: CheckIconPosition::Left,
            cb_popover_width: PopoverWidth::Target,
            cb_popover_selected: Some("rust".into()),
            cb_popover_search,
            ms_selected: vec!["rust".into(), "ts".into()],
            ms_search_input,
            ms_cfg: MultiSelectConfig::default(),
            pill_demo_items: vec![
                "GPUI 0.3".into(),
                "Fluent Design".into(),
                "DirectX 11".into(),
                "Windows 11".into(),
            ],
            pill_demo_size: PillSize::Sm,
            pill_demo_variant: PillVariant::Subtle,
            pill_demo_removable: true,
            pill_demo_disabled: false,
            select_value: Some("rust".into()),
            select_search,
            select_cfg: SelectConfig::default(),
            tags_input_items: vec!["rust".into(), "gpui".into(), "fluent".into()],
            tags_field,
            tags_cfg: TagsInputConfig::default(),
            tags_show_error: false,
            tree_select_state,
            tree_select_search,
            ts_cfg: TreeSelectConfig::default(),

            loading_ov_cfg: LoadingOverlayConfig {
                visible: true,
                label: Some("Syncing workspace...".into()),
                ..Default::default()
            },
            popover_cfg: PopoverConfig {
                title: Some("Quick Filter Popover".into()),
                ..Default::default()
            },
            popover_toggle: true,
            tip_pos: ToolTipPosition::Top,
            tip_variant: TooltipVariant::Default,
            tip_with_arrow: true,
            tip_multiline: false,
            tip_disabled: false,
            tip_always_open: false,
            tip_follow_cursor: false,
            menu_wrap_checked: true,
            menu_radio_choice: "compact".into(),
            open_submenu_id: None,
            tip_tail: TeachingTipTailPosition::Top,
            tip_step: 0,
            msg_dialog_open: false,
            folder_dialog_open: false,
            folders: vec![
                r"C:\Projects\gpui-fluent-widgets".into(),
                r"D:\Media\Exports".into(),
            ],

            toasts: InfoBarManager::new(),
            toast_pos: InfoBarPosition::TopRight,
            toast_override_pos: None,
            toast_auto_close: true,
            toast_duration_ms: DEFAULT_TOAST_DURATION_MS,
            toast_show_progress: true,
            badge_level: InfoBadgeLevel::Attention,
            badge_pos: InfoBadgePosition::TopRight,
            progress_val: 0.62,
            progress_paused: false,
            progress_bar_h: 6.0,
            progress_ring_sz: 54.0,
            det_running: false,
            indet_running: true,
            state_tip_done: false,
            state_tip_progress: None,
            state_tip_running: false,
            state_tip_floating: false,

            click_count: 0,
            btn_variant: ButtonVariant::Primary,
            btn_disabled: false,
            toggle_on: true,
            pill_selected: true,
            btn_progress: 0.0,
            btn_running: false,
            switch_on: true,
            switch_pos: IndicatorPosition::Left,
            check_state: CheckBoxState::PartiallyChecked,
            check_disabled: false,
            sub_check_on: true,
            radio_idx: 0,
            slider_val: 62.0,
            slider_hollow: false,
            range_lo: 20.0,
            range_hi: 75.0,
            vslider_val: 58.0,
            spin_box_entity,
            spin_int_entity,
            spin_val: 24,
            spin_step: 0.5,
            spin_decimals: 2,
            spin_wheel_mode: SpinWheelMode::WhenFocused,
            spin_keyboard_input: true,
            spin_compact: false,
            double_val: 12.5,
            search_input,
            password_input,
            password_revealed: false,
            notes_input,
            notes_resizable: true,
            pin_input,
            pin_len: 6,
            pin_masked: false,
            pin_alphanumeric: false,
            file_path: "No file chosen yet".into(),
            folder_path: "No folder chosen yet".into(),
            shortcut: "Ctrl+Shift+P".into(),
            shortcut_recording: false,
            picker_color: t.accent,
            hex_input,

            cal_mode: CalendarViewMode::Day,
            cal_year: today.year(),
            cal_month: today.month(),
            cal_date: today,
            draft_year_idx: (today.year() - 2020).clamp(0, 10) as usize,
            draft_month_idx: today.month().saturating_sub(1) as usize,
            draft_day_idx: today.day().saturating_sub(1) as usize,
            date_fmt: DateFormat::Ymd,
            hour: 14,
            minute: 30,
            draft_hour: 14,
            draft_minute: 30,
            use_am_pm: false,

            pivot_active_id: "code".into(),
            pivot_show_icons: true,
            pivot_show_badges: false,
            pivot_disable_last: false,
            crumb_active: "comp".into(),
            crumb_max_visible: 4,
            seg_id: "all".into(),
            seg_tool_id: "grid".into(),
            seg_tool_pill: false,
            tabs: vec![
                TabItem {
                    id: "tab-1".into(),
                    title: "main.rs".into(),
                    icon: Some("code"),
                    closable: true,
                },
                TabItem {
                    id: "tab-2".into(),
                    title: "data_table.rs".into(),
                    icon: Some("code"),
                    closable: true,
                },
            ],
            active_tab: "tab-1".into(),
            next_tab_num: 3,
            step_idx: 1,
            stacked_idx: 0,
            stacked_transition: StackedTransition::PopUp,

            data_table,
            selected_list: Some("item-1".into()),
            vlist_items,
            vlist_handle: UniformListScrollHandle::new(),
            vlist_height: 220.0,
            vlist_smooth_override: None,
            expanded_tree: vec!["src".into(), "common".into()],
            checked_tree: vec!["dt".into()],
            avatar_photo,
            avatar_size: 48.0,
            crop_circular: true,
            gallery_items,
            gallery_masonry: true,
            gallery_cols: 3,
            gallery_card_h: 130.0,
            gallery_selected_id: None,
            carousel_idx: 0,
            carousel_h: 220.0,
            lightbox_open: false,
            lightbox_zoom: 100,
            compare_split: 0.5,
            flip_idx: 0,
            track_idx: 0,
            playing: false,
            muted: false,
            position_secs: 42,
            volume: 0.75,
            chart_scale: 1.0,
            chart_height: 150.0,
            chat_streaming_demo: false,
            chat_messages: vec![
                ChatMessage {
                    role: ChatRole::Assistant,
                    sender: "Assistant".into(),
                    content: "Welcome to gpui-fluent-widgets! Every component now has its own interactive docs page.".into(),
                    code_block: None,
                    streaming: false,
                },
                ChatMessage {
                    role: ChatRole::User,
                    sender: "You".into(),
                    content: "Show me the new DataTable and Combobox suite!".into(),
                    code_block: None,
                    streaming: false,
                },
            ],
            chat_input,
            folder_card_open: true,

            focus_handle: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            _subs: subs,
        };

        // Background ticker for playing media player
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let ok = this.update(cx, |app, cx| {
                    if app.playing {
                        app.position_secs = (app.position_secs + 1) % 214;
                        cx.notify();
                    }
                });
                if ok.is_err() {
                    break;
                }
            }
        })
        .detach();

        app
    }
}
