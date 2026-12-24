# Component Reference

Complete catalog of widgets, layout primitives, popovers, and utilities included in `gpui-fluent-widgets` (`v0.1.0`, GPUI `0.3.0`).

## Per-Component Guides

| Category | Guide | Key Exports |
| --- | --- | --- |
| Window & Backdrops | [window.md](components/window.md) | `fluent_frameless_window`, `fluent_frameless_title_bar`, `fluent_frameless_window_options_with_backdrop`, `WindowBackdrop`, `apply_window_backdrop`, `splash_screen` |
| Popovers & Windows | [popover.md](components/popover.md) | `PopupWindowManager`, `PopupWindowOptions`, `PopupAnchorRegistry`, `popover_anchor`, `PopoverPlacement`, `anchored_popover`, `popover_backdrop` |
| Overlays | [overlays.md](components/overlays.md) | `loading_overlay`, `loading_overlay_host`, `fluent_popover_surface`, `PopoverWidth`, `TooltipConfig`, `fluent_tooltip_host`, `FluentTooltipHost` |
| Layout & Scroll | [layout.md](components/layout.md) | `Center`, `Flex`, `Group`, `Stack`, `Space`, `SpacingSize`, `scroll_area`, `scroll_area_with_smooth`, `fluent_v_scrollbar`, `fluent_h_scrollbar`, `handle_fluent_scroll_event` |
| Grid & Splitter | [splitter_grid.md](components/splitter_grid.md) | `SimpleGrid`, `Grid`, `GridCol`, `ResponsiveValue`, `FluentSplitter`, `SplitterState`, `SplitterConfig`, `handle_splitter_drag_move` |
| Combobox Suite | [combo_box.md](components/combo_box.md) | `fluent_autocomplete`, `fluent_cascader_trigger`, `combobox_dropdown`, `combobox_popover_trigger`, `fluent_multi_select`, `fluent_pill`, `pills_input`, `fluent_select_trigger`, `fluent_tags_input`, `fluent_tree_select_trigger`, `PopoverWidth` |
| DataTable | [data_table.md](components/data_table.md) | `FluentDataTable`, `DataTableColumn`, `DataTableRow`, `DataTableEvent`, `DataColumnKind`, `DataAggregation`, `DataSelectionMode`, `TableDensity` |
| CodeView | [code_view.md](components/code_view.md) | `FluentCodeView`, `CodeLanguage` (19 languages), `CustomLanguageSpec`, `CustomTokenizer` |
| Buttons | [buttons.md](components/buttons.md) | `ButtonVariant`, `push_button`, `round_push_button`, `round_tool_button`, `toggle_push_button`, `pill_push_button`, `dropdown_push_button`, `split_push_button`, `progress_button`, `chip`, `tag` |
| Selection & Filters | [selection.md](components/selection.md) | `CheckBoxState`, `fluent_checkbox`, `subtitle_checkbox`, `radio_button`, `subtitle_radio_button`, `fluent_switch`, `switch_button`, `lite_filter`, `exclusive_lite_filter` |
| Sliders | [sliders.md](components/sliders.md) | `fluent_slider`, `fluent_slider_with_style`, `range_slider`, `vertical_slider`, `handle_slider_drag_move`, `end_slider_drag` |
| Spin Boxes | [spin_box.md](components/spin_box.md) | `FluentSpinBox`, `SpinBoxEvent`, `SpinWheelMode`, `spin_box`, `double_spin_box`, `editable_spin_box`, `spin_flyout_view` |
| Text & PIN Inputs | [text_inputs.md](components/text_inputs.md) | `FluentTextInput`, `FluentPinInput`, `PinInputEvent`, `handle_textbox_resize_move`, `search_line_edit`, `password_line_edit`, `completer_menu`, `line_edit_menu` |
| Pickers | [pickers.md](components/pickers.md) | `file_picker_row`, `folder_picker_row`, `shortcut_picker`, `format_recorded_keystroke` |
| Date & Time | [date_time.md](components/date_time.md) | `CalendarViewMode`, `DateFormat`, `calendar_drilldown_view`, `calendar_picker_trigger`, `date_picker_row`, `time_picker_trigger`, `time_picker_panel`, `time_picker_row`, `picker_panel` |
| Navigation | [navigation.md](components/navigation.md) | `pivot_bar`, `FluentPivotBar`, `PivotItem`, `navigation_panel_with_options`, `NavigationPanelOptions`, `navigation_submenu_popup`, `breadcrumb_bar_elided`, `segmented_widget`, `tab_bar`, `stepper_step`, `animated_stacked_widget` |
| Menus & Command Bars | [menus.md](components/menus.md) | `MenuIndicatorType`, `MenuAction`, `round_menu`, `round_menu_with_submenus`, `CommandItem`, `command_bar`, `command_bar_view` |
| Dialogs & Callouts | [dialogs.md](components/dialogs.md) | `mask_dialog_overlay`, `message_box`, `navigation_dialog`, `folder_list_dialog`, `flyout_view_closable`, `teaching_tip_view_rich`, `TeachingTipTailPosition`, `color_dialog_with_alpha`, `color_palette_popover` |
| Status & Progress | [status.md](components/status.md) | `InfoBarSeverity`, `InfoBarManager`, `InfoBarOptions`, `info_bar_overlay_themed`, `info_badge_overlay`, `progress_bar`, `indeterminate_progress_bar_animated`, `progress_ring`, `indeterminate_progress_ring_animated`, `state_tool_tip_with_progress` |
| Views & Pagers | [views.md](components/views.md) | `scrollable_virtualized_list`, `scrollable_virtualized_list_with_smooth`, `list_view`, `tree_view`, `tree_view_checkable`, `sortable_table_view`, `fluent_pagination_bar`, `flip_view`, `vertical_flip_view`, `pips_pager` |
| Gallery & Images | [gallery.md](components/gallery.md) | `GalleryItem`, `image_gallery_grid`, `masonry_gallery`, `thumbnail_strip`, `image_carousel`, `image_lightbox`, `image_comparison_slider`, `image_magnifier`, `avatar_widget`, `image_cropper_frame` |
| Cards | [cards.md](components/cards.md) | `group_box`, `card_widget`, `simple_card_widget`, `elevated_card_widget`, `header_card_widget`, `group_header_card_widget`, `badge`, `section_label` |
| Setting Cards | [settings.md](components/settings.md) | `setting_card`, `setting_card_group`, `switch_setting_card`, `range_setting_card`, `push_setting_card`, `folder_list_setting_card`, `expand_setting_card`, `skin_card` |
| Translucent Surfaces | [material.md](components/material.md) | `AcrylicBrush`, `acrylic_widget`, `acrylic_flyout`, `acrylic_control`, `acrylic_menu`, `acrylic_combo_box`, `acrylic_line_edit`, `acrylic_tool_tip` |
| Media & Meters | [media.md](components/media.md) | `simple_media_play_bar`, `standard_media_play_bar`, `volume_view`, `video_widget_frame`, `audio_signal_status`, `audio_db_meter_canvas`, `dual_input_meter` |
| Data Viz & Chat | [data_viz.md](components/data_viz.md) | `ChartPoint`, `bar_chart`, `line_chart`, `donut_chart`, `gauge_chart`, `scatter_chart`, `radar_chart`, `audio_waveform_widget`, `ChatMessage`, `chat_widget` |
| Icons | [icons.md](components/icons.md) | `FluentIcon`, `LucideIcon`, `fluent_icon`, `lucide_icon`, `icon_widget`, `FluentAssets` |
| Theming & Utilities | [theming_utilities.md](components/theming_utilities.md) | `FluentTheme`, `FluentSkinSet`, `WindowBackdrop`, `FluentMotion`, `MaxFps`, `FluentScrollConfig`, `FluentToastConfig`, `VERSION`, `version_info`, `Router`, `ConfigValidator`, `SmoothScrollEngine` |
