use super::DemoApp;
use crate::routes::DemoPage;
use gpui::*;
use gpui_fluent_widgets::prelude::*;

impl DemoApp {
    fn render_active_page(&self, t: FluentTheme, cx: &mut Context<Self>) -> Div {
        match self.page {
            DemoPage::Home => crate::pages::window_layout::render_home(self, t, cx),
            DemoPage::FramelessWindow => {
                crate::pages::window_layout::render_frameless_window_page(self, t, cx)
            }
            DemoPage::PopupWindow => {
                crate::pages::window_layout::render_popup_window_page(self, t, cx)
            }
            DemoPage::Center => crate::pages::window_layout::render_center_page(self, t, cx),
            DemoPage::Flex => crate::pages::window_layout::render_flex_page(self, t, cx),
            DemoPage::Group => crate::pages::window_layout::render_group_page(self, t, cx),
            DemoPage::Stack => crate::pages::window_layout::render_stack_page(self, t, cx),
            DemoPage::Space => crate::pages::window_layout::render_space_page(self, t, cx),
            DemoPage::SimpleGrid => {
                crate::pages::window_layout::render_simple_grid_page(self, t, cx)
            }
            DemoPage::Grid => crate::pages::window_layout::render_grid_page(self, t, cx),
            DemoPage::Splitter => crate::pages::window_layout::render_splitter_page(self, t, cx),

            DemoPage::Autocomplete => {
                crate::pages::combobox::render_autocomplete_page(self, t, cx)
            }
            DemoPage::Cascader => crate::pages::combobox::render_cascader_page(self, t, cx),
            DemoPage::Combobox => crate::pages::combobox::render_combobox_page(self, t, cx),
            DemoPage::ComboboxPopover => {
                crate::pages::combobox::render_combobox_popover_page(self, t, cx)
            }
            DemoPage::MultiSelect => crate::pages::combobox::render_multi_select_page(self, t, cx),
            DemoPage::Pill => crate::pages::combobox::render_pill_page(self, t, cx),
            DemoPage::Select => crate::pages::combobox::render_select_page(self, t, cx),
            DemoPage::TagsInput => crate::pages::combobox::render_tags_input_page(self, t, cx),
            DemoPage::TreeSelect => crate::pages::combobox::render_tree_select_page(self, t, cx),

            DemoPage::PushButton => crate::pages::inputs::render_push_button_page(self, t, cx),
            DemoPage::SwitchButton => crate::pages::inputs::render_switch_page(self, t, cx),
            DemoPage::CheckBox => crate::pages::inputs::render_checkbox_page(self, t, cx),
            DemoPage::RadioButton => crate::pages::inputs::render_radio_page(self, t, cx),
            DemoPage::Slider => crate::pages::inputs::render_slider_page(self, t, cx),
            DemoPage::SpinBox => crate::pages::inputs::render_spin_box_page(self, t, cx),
            DemoPage::TextInput => crate::pages::inputs::render_text_input_page(self, t, cx),
            DemoPage::PinInput => crate::pages::inputs::render_pin_input_page(self, t, cx),
            DemoPage::FilePicker => crate::pages::inputs::render_file_picker_page(self, t, cx),
            DemoPage::ShortcutPicker => {
                crate::pages::inputs::render_shortcut_picker_page(self, t, cx)
            }
            DemoPage::ColorPicker => crate::pages::inputs::render_color_picker_page(self, t, cx),

            DemoPage::CalendarPicker => {
                crate::pages::datetime_nav::render_calendar_picker_page(self, t, cx)
            }
            DemoPage::DatePicker => {
                crate::pages::datetime_nav::render_date_picker_page(self, t, cx)
            }
            DemoPage::TimePicker => {
                crate::pages::datetime_nav::render_time_picker_page(self, t, cx)
            }
            DemoPage::Pivot => crate::pages::datetime_nav::render_pivot_page(self, t, cx),
            DemoPage::BreadcrumbBar => {
                crate::pages::datetime_nav::render_breadcrumb_page(self, t, cx)
            }
            DemoPage::SegmentedWidget => {
                crate::pages::datetime_nav::render_segmented_page(self, t, cx)
            }
            DemoPage::TabBar => crate::pages::datetime_nav::render_tab_bar_page(self, t, cx),
            DemoPage::StepBar => crate::pages::datetime_nav::render_step_bar_page(self, t, cx),
            DemoPage::StackedWidget => {
                crate::pages::datetime_nav::render_stacked_widget_page(self, t, cx)
            }
            DemoPage::CommandBar => {
                crate::pages::datetime_nav::render_command_bar_page(self, t, cx)
            }

            DemoPage::LoadingOverlay => {
                crate::pages::overlays_status::render_loading_overlay_page(self, t, cx)
            }
            DemoPage::Popover => crate::pages::overlays_status::render_popover_page(self, t, cx),
            DemoPage::Tooltip => crate::pages::overlays_status::render_tooltip_page(self, t, cx),
            DemoPage::RoundMenu => {
                crate::pages::overlays_status::render_round_menu_page(self, t, cx)
            }
            DemoPage::Flyout => crate::pages::overlays_status::render_flyout_page(self, t, cx),
            DemoPage::TeachingTip => {
                crate::pages::overlays_status::render_teaching_tip_page(self, t, cx)
            }
            DemoPage::MessageBox => {
                crate::pages::overlays_status::render_message_box_page(self, t, cx)
            }
            DemoPage::InfoBar => crate::pages::overlays_status::render_info_bar_page(self, t, cx),
            DemoPage::InfoBadge => {
                crate::pages::overlays_status::render_info_badge_page(self, t, cx)
            }
            DemoPage::ProgressBar => {
                crate::pages::overlays_status::render_progress_page(self, t, cx)
            }
            DemoPage::StateToolTip => {
                crate::pages::overlays_status::render_state_tooltip_page(self, t, cx)
            }

            DemoPage::DataTable => crate::pages::data_media::render_data_table_page(self, t, cx),
            DemoPage::VirtualizedList => crate::pages::data_media::render_vlist_page(self, t, cx),
            DemoPage::TreeView => crate::pages::data_media::render_tree_view_page(self, t, cx),
            DemoPage::Avatar => crate::pages::data_media::render_avatar_page(self, t, cx),
            DemoPage::Gallery => crate::pages::data_media::render_gallery_page(self, t, cx),
            DemoPage::ImageCarousel => {
                crate::pages::data_media::render_image_carousel_page(self, t, cx)
            }
            DemoPage::FlipView => crate::pages::data_media::render_flip_view_page(self, t, cx),
            DemoPage::CodeView => crate::pages::data_media::render_code_view_page(self, t, cx),
            DemoPage::MediaPlayer => {
                crate::pages::data_media::render_media_player_page(self, t, cx)
            }
            DemoPage::Charts => crate::pages::data_media::render_charts_page(self, t, cx),
            DemoPage::ChatView => crate::pages::data_media::render_chat_view_page(self, t, cx),
            DemoPage::SettingCards => {
                crate::pages::data_media::render_setting_cards_page(self, t, cx)
            }
            DemoPage::ThemeAndSkins => {
                crate::pages::data_media::render_theme_skins_page(self, t, cx)
            }
        }
    }
}

impl Focusable for DemoApp {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for DemoApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.toasts.prune_expired();
        let t = self.theme();
        apply_window_backdrop(window, t);
        let is_max = window.is_maximized();
        let nav_items = self.build_sidebar_items();

        let mut title_cfg = FluentTitleBarConfig::new("gpui-fluent-widgets")
            .with_icon("sparkles")
            .with_back_button(self.frame_show_back, !self.nav_history.is_empty())
            .with_height(self.frame_title_height);
        if self.frame_show_subtitle {
            title_cfg = title_cfg.with_subtitle(format!("v{VERSION} • Interactive Component Docs"));
        }

        let theme_toggle_btn = div()
            .id("tb-theme-quick")
            .h(px(26.0))
            .px(px(8.0))
            .rounded(px(5.0))
            .flex()
            .items_center()
            .gap(px(5.0))
            .cursor_pointer()
            .hover(move |s| s.bg(t.bg_control_hover))
            .child(fluent_icon(
                if t.is_dark { "sun" } else { "moon" },
                13.0,
                t.text_secondary,
            ))
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(t.text_secondary)
                    .child(match self.theme_mode {
                        ThemeMode::System => "System",
                        ThemeMode::Dark => "Dark",
                        ThemeMode::Light => "Light",
                    }),
            )
            .on_click(cx.listener(|this, _, win, cx| {
                this.theme_mode = match this.theme_mode {
                    ThemeMode::System => ThemeMode::Dark,
                    ThemeMode::Dark => ThemeMode::Light,
                    ThemeMode::Light => ThemeMode::System,
                };
                let next_t = this.theme();
                apply_window_backdrop(win, next_t);
                this.sync_theme_to_inputs(cx);
                cx.notify();
            }));

        let title_bar = fluent_frameless_title_bar(
            t,
            is_max,
            title_cfg,
            Some(Box::new(cx.listener(|this, _, _, cx| {
                this.go_back(cx);
            }))),
            Some(theme_toggle_btn.into_any_element()),
        );

        let sidebar = navigation_panel_with_options(
            t,
            "demo-rail",
            self.nav_mode,
            &nav_items,
            self.page.route_key(),
            &self.nav_expanded_groups,
            None,
            NavigationPanelOptions::new()
                .frameless()
                .scrollable(self.sidebar_scrollable)
                .scroll_handle(self.sidebar_scroll.clone())
                .anchors(self.popups.anchors.clone()),
            cx.listener(|this, route: &String, _, cx| {
                if let Some(p) = DemoPage::from_route(route) {
                    this.navigate_to(p, cx);
                }
            }),
            cx.listener(|this, grp: &String, win, cx| {
                if this.nav_mode != NavigationDisplayMode::Expand {
                    this.open_sidebar_submenu(grp.clone(), win, cx);
                } else {
                    if let Some(pos) = this.nav_expanded_groups.iter().position(|g| g == grp) {
                        this.nav_expanded_groups.remove(pos);
                    } else {
                        this.nav_expanded_groups.push(grp.clone());
                    }
                    cx.notify();
                }
            }),
            cx.listener(|this, _, _, cx| {
                this.close_popovers(cx);
                this.nav_mode = if this.nav_mode == NavigationDisplayMode::Expand {
                    NavigationDisplayMode::Compact
                } else {
                    NavigationDisplayMode::Expand
                };
                cx.notify();
            }),
        );

        let page_content = animated_stacked_widget(
            t,
            SharedString::from(format!("demo-page-{}", self.page.route_key())),
            StackedTransition::Opacity,
            div()
                .w_full()
                .max_w(px(1160.0))
                .mx_auto()
                .p(px(22.0))
                .pb(px(56.0))
                .child(self.render_active_page(t, cx)),
        );

        let canvas_scroll = scroll_area(t, "demo-main-scroll", &self.scroll, page_content);
        // Mount toast overlay INSIDE the canvas viewport (below the titlebar) so toast close buttons
        // can never collide with the frameless window's Close/Minimize/Maximize caption controls!
        let mut canvas_body = div().relative().size_full().child(canvas_scroll);
        if !self.toasts.items().is_empty() {
            canvas_body = canvas_body.child(
                deferred(info_bar_overlay_themed(
                    t,
                    &self.toasts,
                    cx.listener(|this, id: &u64, _, cx| {
                        this.toasts.dismiss(*id);
                        cx.notify();
                    }),
                ))
                .with_priority(90),
            );
        }
        if self.state_tip_floating {
            let st_title = if self.state_tip_done {
                "Export completed"
            } else if self.state_tip_progress.is_some() {
                "Packaging artifacts..."
            } else {
                "Preparing build workspace..."
            };
            let st_body = if self.state_tip_done {
                "Bundle saved cleanly — click × to close."
            } else {
                "Running in background while you browse docs..."
            };
            canvas_body = canvas_body.child(
                deferred(
                    div()
                        .absolute()
                        .bottom(px(16.0))
                        .right(px(18.0))
                        .child(state_tool_tip_with_progress(
                            t,
                            "demo-stt-float",
                            st_title,
                            st_body,
                            self.state_tip_progress,
                            self.state_tip_done,
                            Some(Box::new(cx.listener(|this, _, _, cx| {
                                this.state_tip_floating = false;
                                cx.notify();
                            }))),
                        )),
                )
                .with_priority(88),
            );
        }

        let status_bar = self.frame_show_status_bar.then(|| {
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(10.5))
                .text_color(t.text_muted)
                .child(format!(
                    "Page: {} • Toast: {} • Motion: {:?}",
                    self.page.route_key(),
                    t.toast.position.label(),
                    self.motion_preset
                ))
                .child(format!(
                    "Theme: {} ({})",
                    if t.is_dark { "Dark" } else { "Light" },
                    if self.theme_mode == ThemeMode::System {
                        "Follow System"
                    } else {
                        "Manual"
                    }
                ))
                .into_any_element()
        });

        let mut root = div()
            .id("demo-app-root")
            .track_focus(&self.focus_handle)
            .font_family(interface_font(cx))
            .relative()
            .size_full()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.popups.has_non_focused_open() {
                        this.close_popovers(cx);
                        cx.notify();
                    }
                }),
            )
            .on_mouse_move(cx.listener(|_this, ev: &MouseMoveEvent, win, cx| {
                let s1 = handle_scrollbar_drag_move(ev, win);
                let s2 = handle_slider_drag_move(ev, win, cx);
                let s3 = handle_textbox_resize_move(ev, win, cx);
                let s4 = handle_splitter_drag_move(ev, win, cx);
                let s5 = handle_datatable_resize_move(ev, win, cx);
                if s1 || s2 || s3 || s4 || s5 {
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|_, _, _, _| {
                    end_scrollbar_drag();
                    end_slider_drag();
                    end_textbox_resize();
                    end_splitter_drag();
                    end_datatable_resize();
                }),
            )
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                if this.shortcut_recording {
                    let mut parts = Vec::new();
                    if ev.keystroke.modifiers.control {
                        parts.push("Ctrl".to_string());
                    }
                    if ev.keystroke.modifiers.alt {
                        parts.push("Alt".to_string());
                    }
                    if ev.keystroke.modifiers.shift {
                        parts.push("Shift".to_string());
                    }
                    let k = ev.keystroke.key.to_uppercase();
                    if !matches!(k.as_str(), "CONTROL" | "SHIFT" | "ALT") {
                        parts.push(k);
                        this.shortcut = parts.join("+");
                        this.shortcut_recording = false;
                        cx.stop_propagation();
                        cx.notify();
                    }
                } else if ev.keystroke.key == "escape" {
                    if this.msg_dialog_open || this.folder_dialog_open || this.lightbox_open {
                        this.msg_dialog_open = false;
                        this.folder_dialog_open = false;
                        this.lightbox_open = false;
                        cx.notify();
                    } else if this.popups.has_open() {
                        this.close_popovers(cx);
                        cx.notify();
                    }
                }
            }))
            .child(fluent_frameless_window(
                t,
                is_max,
                title_bar,
                Some(sidebar.into_any_element()),
                canvas_body,
                status_bar,
            ));

        // Blocking modal MessageBox overlay
        if self.msg_dialog_open {
            root = root.child(mask_dialog_overlay(
                t,
                message_box(
                    t,
                    "Blocking Modal Dialog",
                    "Try clicking buttons behind this scrim — GPUI `.occlude()` blocks all background pointer events cleanly.",
                    "Confirm",
                    "Cancel",
                    cx.listener(|this, _, _, cx| {
                        this.msg_dialog_open = false;
                        this.push_toast(
                            InfoBarSeverity::Success,
                            "Confirmed",
                            "Modal dialog action accepted.",
                            cx,
                        );
                    }),
                    cx.listener(|this, _, _, cx| {
                        this.msg_dialog_open = false;
                        cx.notify();
                    }),
                ),
            ));
        }

        // Blocking modal FolderListDialog overlay
        if self.folder_dialog_open {
            root = root.child(mask_dialog_overlay(
                t,
                folder_list_dialog(
                    t,
                    "Watched Folders",
                    &self.folders,
                    cx.listener(|this, _, _, cx| {
                        this.add_watched_folder_native(cx);
                    }),
                    cx.listener(|this, idx: &usize, _, cx| {
                        if *idx < this.folders.len() {
                            this.folders.remove(*idx);
                            cx.notify();
                        }
                    }),
                    cx.listener(|this, _, _, cx| {
                        this.folder_dialog_open = false;
                        cx.notify();
                    }),
                ),
            ));
        }

        // Blocking Image Lightbox overlay
        if self.lightbox_open && !self.gallery_items.is_empty() {
            let cur_idx = self
                .gallery_selected_id
                .as_deref()
                .and_then(|id| self.gallery_items.iter().position(|g| g.id == id))
                .unwrap_or(0);
            root = root.child(
                deferred(image_lightbox(
                    t,
                    "demo-lb",
                    &self.gallery_items,
                    cur_idx,
                    self.lightbox_zoom,
                    cx.listener(|this, idx: &usize, _, cx| {
                        if let Some(it) = this.gallery_items.get(*idx) {
                            this.gallery_selected_id = Some(it.id.clone());
                            cx.notify();
                        }
                    }),
                    cx.listener(|this, z: &u32, _, cx| {
                        this.lightbox_zoom = *z;
                        cx.notify();
                    }),
                    cx.listener(|this, _, _, cx| {
                        this.lightbox_open = false;
                        cx.notify();
                    }),
                ))
                .with_priority(105),
            );
        }

        root
    }
}
