mod actions;
mod init;
mod popup_content;
mod popup_content_menus;
mod popups;
mod render;
mod sidebar;

use crate::doc_kit::DocTab;
use crate::routes::DemoPage;
use chrono::NaiveDate;
use gpui::*;
use gpui_fluent_widgets::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

pub(crate) struct DemoApp {
    // Shell, docs & search
    pub(crate) page: DemoPage,
    pub(crate) nav_history: Vec<DemoPage>,
    pub(crate) doc_tabs: HashMap<&'static str, DocTab>,
    pub(crate) doc_code_view: Entity<FluentCodeView>,
    pub(crate) doc_code_typical: Entity<FluentCodeView>,
    pub(crate) standalone_code_view: Entity<FluentCodeView>,
    pub(crate) code_demo_line_numbers: bool,
    pub(crate) code_demo_scrollbars: bool,
    pub(crate) code_demo_lang_key: String,
    pub(crate) home_search: Entity<FluentTextInput>,

    // Popups, navigation & theme/motion
    pub(crate) popups: PopupWindowManager,
    pub(crate) popup_follow_window: bool,
    pub(crate) nav_mode: NavigationDisplayMode,
    pub(crate) nav_expanded_groups: Vec<String>,
    pub(crate) sidebar_scrollable: bool,
    pub(crate) sidebar_scroll: ScrollHandle,
    pub(crate) collapsed_submenu_group: Option<String>,
    pub(crate) theme_mode: ThemeMode,
    pub(crate) system_is_dark: bool,
    pub(crate) skin: FluentSkinSet,
    pub(crate) window_backdrop: WindowBackdrop,
    pub(crate) custom_accent: Option<Rgba>,
    pub(crate) use_custom_accent: bool,
    pub(crate) motion_preset: AnimationPreset,
    pub(crate) max_fps: MaxFps,
    pub(crate) smooth_scroll_enabled: bool,
    pub(crate) smooth_scroll_mode: SmoothMode,

    // Window frame params
    pub(crate) frame_show_back: bool,
    pub(crate) frame_show_status_bar: bool,
    pub(crate) frame_show_subtitle: bool,
    pub(crate) frame_title_height: f32,

    // Layout params
    pub(crate) center_inline: bool,
    pub(crate) flex_dir: FlexDir,
    pub(crate) flex_wrap: LayoutWrap,
    pub(crate) flex_justify: LayoutJustify,
    pub(crate) flex_align: LayoutAlign,
    pub(crate) flex_gap: SpacingSize,
    pub(crate) group_justify: LayoutJustify,
    pub(crate) group_gap: SpacingSize,
    pub(crate) group_grow: bool,
    pub(crate) stack_align: LayoutAlign,
    pub(crate) stack_justify: LayoutJustify,
    pub(crate) stack_gap: SpacingSize,
    pub(crate) space_h_size: SpacingSize,
    pub(crate) space_w_size: SpacingSize,
    pub(crate) simple_grid_cols: usize,
    pub(crate) simple_grid_spacing: f32,
    pub(crate) simple_grid_vspacing: f32,
    pub(crate) grid_gutter: f32,
    pub(crate) grid_grow: bool,
    pub(crate) grid_justify: GridJustify,
    pub(crate) grid_align: GridAlign,
    pub(crate) grid_col1_span: u16,
    pub(crate) grid_col4_offset: u16,
    pub(crate) splitter_state: SplitterState,
    pub(crate) splitter_cfg: SplitterConfig,

    // Combobox family
    pub(crate) autocomplete_input: Entity<FluentTextInput>,
    pub(crate) ac_cfg: AutocompleteConfig,
    pub(crate) ac_async_results: Vec<ComboboxOption>,
    pub(crate) ac_debounce_seq: u64,
    pub(crate) ac_search_count: usize,
    pub(crate) cascader_state: CascaderState,
    pub(crate) cascader_cfg: CascaderConfig,
    pub(crate) cb_state: ComboboxState,
    pub(crate) cb_prim_selected: String,
    pub(crate) cb_rich_selected: String,
    pub(crate) cb_check_pos: CheckIconPosition,
    pub(crate) cb_popover_width: PopoverWidth,
    pub(crate) cb_popover_selected: Option<String>,
    pub(crate) cb_popover_search: Entity<FluentTextInput>,
    pub(crate) ms_selected: Vec<String>,
    pub(crate) ms_search_input: Entity<FluentTextInput>,
    pub(crate) ms_cfg: MultiSelectConfig,
    pub(crate) pill_demo_items: Vec<String>,
    pub(crate) pill_demo_size: PillSize,
    pub(crate) pill_demo_variant: PillVariant,
    pub(crate) pill_demo_removable: bool,
    pub(crate) pill_demo_disabled: bool,
    pub(crate) select_value: Option<String>,
    pub(crate) select_search: Entity<FluentTextInput>,
    pub(crate) select_cfg: SelectConfig,
    pub(crate) tags_input_items: Vec<String>,
    pub(crate) tags_field: Entity<FluentTextInput>,
    pub(crate) tags_cfg: TagsInputConfig,
    pub(crate) tags_show_error: bool,
    pub(crate) tree_select_state: TreeSelectState,
    pub(crate) tree_select_search: Entity<FluentTextInput>,
    pub(crate) ts_cfg: TreeSelectConfig,

    // Overlays
    pub(crate) loading_ov_cfg: LoadingOverlayConfig,
    pub(crate) popover_cfg: PopoverConfig,
    pub(crate) popover_toggle: bool,
    pub(crate) tip_pos: ToolTipPosition,
    pub(crate) tip_variant: TooltipVariant,
    pub(crate) tip_with_arrow: bool,
    pub(crate) tip_multiline: bool,
    pub(crate) tip_disabled: bool,
    pub(crate) tip_always_open: bool,
    pub(crate) tip_follow_cursor: bool,
    pub(crate) menu_wrap_checked: bool,
    pub(crate) menu_radio_choice: String,
    pub(crate) open_submenu_id: Option<String>,
    pub(crate) tip_tail: TeachingTipTailPosition,
    pub(crate) tip_step: usize,
    pub(crate) msg_dialog_open: bool,
    pub(crate) folder_dialog_open: bool,
    pub(crate) folders: Vec<String>,

    // Feedback & Toast auto-close + global/override placement
    pub(crate) toasts: InfoBarManager,
    pub(crate) toast_pos: InfoBarPosition,
    pub(crate) toast_override_pos: Option<InfoBarPosition>,
    pub(crate) toast_auto_close: bool,
    pub(crate) toast_duration_ms: u64,
    pub(crate) toast_show_progress: bool,
    pub(crate) badge_level: InfoBadgeLevel,
    pub(crate) badge_pos: InfoBadgePosition,
    pub(crate) progress_val: f32,
    pub(crate) progress_paused: bool,
    pub(crate) progress_bar_h: f32,
    pub(crate) progress_ring_sz: f32,
    pub(crate) det_running: bool,
    pub(crate) indet_running: bool,
    pub(crate) state_tip_done: bool,
    pub(crate) state_tip_progress: Option<f32>,
    pub(crate) state_tip_running: bool,
    pub(crate) state_tip_floating: bool,

    // Inputs
    pub(crate) click_count: usize,
    pub(crate) btn_variant: ButtonVariant,
    pub(crate) btn_disabled: bool,
    pub(crate) toggle_on: bool,
    pub(crate) pill_selected: bool,
    pub(crate) btn_progress: f32,
    pub(crate) btn_running: bool,
    pub(crate) switch_on: bool,
    pub(crate) switch_pos: IndicatorPosition,
    pub(crate) check_state: CheckBoxState,
    pub(crate) check_disabled: bool,
    pub(crate) sub_check_on: bool,
    pub(crate) radio_idx: usize,
    pub(crate) slider_val: f32,
    pub(crate) slider_hollow: bool,
    pub(crate) range_lo: f32,
    pub(crate) range_hi: f32,
    pub(crate) vslider_val: f32,
    pub(crate) spin_box_entity: Entity<FluentSpinBox>,
    pub(crate) spin_int_entity: Entity<FluentSpinBox>,
    pub(crate) spin_val: i64,
    pub(crate) spin_step: f64,
    pub(crate) spin_decimals: usize,
    pub(crate) spin_wheel_mode: SpinWheelMode,
    pub(crate) spin_keyboard_input: bool,
    pub(crate) spin_compact: bool,
    pub(crate) double_val: f64,
    pub(crate) search_input: Entity<FluentTextInput>,
    pub(crate) password_input: Entity<FluentTextInput>,
    pub(crate) password_revealed: bool,
    pub(crate) notes_input: Entity<FluentTextInput>,
    pub(crate) notes_resizable: bool,
    pub(crate) pin_input: Entity<FluentPinInput>,
    pub(crate) pin_len: usize,
    pub(crate) pin_masked: bool,
    pub(crate) pin_alphanumeric: bool,
    pub(crate) file_path: String,
    pub(crate) folder_path: String,
    pub(crate) shortcut: String,
    pub(crate) shortcut_recording: bool,
    pub(crate) picker_color: Rgba,
    pub(crate) hex_input: Entity<FluentTextInput>,

    // Date & Time
    pub(crate) cal_mode: CalendarViewMode,
    pub(crate) cal_year: i32,
    pub(crate) cal_month: u32,
    pub(crate) cal_date: NaiveDate,
    pub(crate) draft_year_idx: usize,
    pub(crate) draft_month_idx: usize,
    pub(crate) draft_day_idx: usize,
    pub(crate) date_fmt: DateFormat,
    pub(crate) hour: u32,
    pub(crate) minute: u32,
    pub(crate) draft_hour: u32,
    pub(crate) draft_minute: u32,
    pub(crate) use_am_pm: bool,

    // Navigation
    pub(crate) pivot_active_id: String,
    pub(crate) pivot_show_icons: bool,
    pub(crate) pivot_show_badges: bool,
    pub(crate) pivot_disable_last: bool,
    pub(crate) crumb_active: String,
    pub(crate) crumb_max_visible: usize,
    pub(crate) seg_id: String,
    pub(crate) seg_tool_id: String,
    pub(crate) seg_tool_pill: bool,
    pub(crate) tabs: Vec<TabItem>,
    pub(crate) active_tab: String,
    pub(crate) next_tab_num: usize,
    pub(crate) step_idx: usize,
    pub(crate) stacked_idx: usize,
    pub(crate) stacked_transition: StackedTransition,

    // Data Display, Media, Settings
    pub(crate) data_table: Entity<FluentDataTable>,
    pub(crate) selected_list: Option<String>,
    pub(crate) vlist_items: Arc<[ListItem]>,
    pub(crate) vlist_handle: UniformListScrollHandle,
    pub(crate) vlist_height: f32,
    pub(crate) vlist_smooth_override: Option<bool>,
    pub(crate) expanded_tree: Vec<String>,
    pub(crate) checked_tree: Vec<String>,
    pub(crate) avatar_photo: Arc<Image>,
    pub(crate) avatar_size: f32,
    pub(crate) crop_circular: bool,
    pub(crate) gallery_items: Vec<GalleryItem>,
    pub(crate) gallery_masonry: bool,
    pub(crate) gallery_cols: usize,
    pub(crate) gallery_card_h: f32,
    pub(crate) gallery_selected_id: Option<String>,
    pub(crate) carousel_idx: usize,
    pub(crate) carousel_h: f32,
    pub(crate) lightbox_open: bool,
    pub(crate) lightbox_zoom: u32,
    pub(crate) compare_split: f32,
    pub(crate) flip_idx: usize,
    pub(crate) track_idx: usize,
    pub(crate) playing: bool,
    pub(crate) muted: bool,
    pub(crate) position_secs: u64,
    pub(crate) volume: f32,
    pub(crate) chart_scale: f32,
    pub(crate) chart_height: f32,
    pub(crate) chat_streaming_demo: bool,
    pub(crate) chat_messages: Vec<ChatMessage>,
    pub(crate) chat_input: Entity<FluentTextInput>,
    pub(crate) folder_card_open: bool,

    // App focus, scroll & subscriptions
    pub(crate) focus_handle: FocusHandle,
    pub(crate) scroll: ScrollHandle,
    _subs: Vec<Subscription>,
}

impl DemoApp {
    pub(crate) fn effective_is_dark(&self) -> bool {
        match self.theme_mode {
            ThemeMode::System => self.system_is_dark,
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
        }
    }

    pub(crate) fn theme(&self) -> FluentTheme {
        let dark = self.effective_is_dark();
        let resolved_skin = match (self.skin, dark) {
            (FluentSkinSet::NordDark | FluentSkinSet::NordLight, true) => FluentSkinSet::NordDark,
            (FluentSkinSet::NordDark | FluentSkinSet::NordLight, false) => FluentSkinSet::NordLight,
            (FluentSkinSet::SolarizedDark | FluentSkinSet::SolarizedLight, true) => {
                FluentSkinSet::SolarizedDark
            }
            (FluentSkinSet::SolarizedDark | FluentSkinSet::SolarizedLight, false) => {
                FluentSkinSet::SolarizedLight
            }
            (FluentSkinSet::DeepOcean | FluentSkinSet::Celadon, true) => FluentSkinSet::DeepOcean,
            (FluentSkinSet::DeepOcean | FluentSkinSet::Celadon, false) => FluentSkinSet::Celadon,
            (FluentSkinSet::DarkGold | FluentSkinSet::PaperInk, true) => FluentSkinSet::DarkGold,
            (FluentSkinSet::DarkGold | FluentSkinSet::PaperInk, false) => FluentSkinSet::PaperInk,
            (_, true) => FluentSkinSet::DefaultDark,
            (_, false) => FluentSkinSet::DefaultLight,
        };
        let mut t = FluentTheme::from_skin(resolved_skin.skin())
            .with_backdrop(self.window_backdrop)
            .with_motion(
                FluentMotion::from_preset(self.motion_preset).with_max_fps(self.max_fps),
            )
            .with_scroll(FluentScrollConfig {
                smooth: self.smooth_scroll_enabled,
                mode: self.smooth_scroll_mode,
            })
            .with_toast(FluentToastConfig {
                position: self.toast_pos,
                duration_ms: if self.toast_auto_close {
                    Some(self.toast_duration_ms)
                } else {
                    None
                },
                show_progress: self.toast_show_progress,
            });
        if self.use_custom_accent
            && let Some(acc) = self.custom_accent
        {
            t = t.with_accent(acc);
        }
        t
    }

    pub(crate) fn sync_theme_to_inputs(&mut self, cx: &mut Context<Self>) {
        let t = self.theme();
        for inp in [
            &self.home_search,
            &self.autocomplete_input,
            &self.cb_popover_search,
            &self.ms_search_input,
            &self.select_search,
            &self.tags_field,
            &self.tree_select_search,
            &self.search_input,
            &self.password_input,
            &self.notes_input,
            &self.hex_input,
            &self.chat_input,
        ] {
            inp.update(cx, |i, cx| i.set_theme(t, cx));
        }
        self.pin_input.update(cx, |p, cx| p.set_theme(t, cx));
        self.spin_box_entity.update(cx, |s, cx| s.set_theme(t, cx));
        self.spin_int_entity.update(cx, |s, cx| s.set_theme(t, cx));
        self.doc_code_view.update(cx, |cv, cx| cv.set_theme(t, cx));
        self.doc_code_typical
            .update(cx, |cv, cx| cv.set_theme(t, cx));
        self.standalone_code_view
            .update(cx, |cv, cx| cv.set_theme(t, cx));
        self.data_table.update(cx, |dt, cx| dt.set_theme(t, cx));
    }

    pub(crate) fn doc_tab(&self, id: &'static str) -> DocTab {
        self.doc_tabs.get(id).copied().unwrap_or_default()
    }

    pub(crate) fn set_doc_tab(&mut self, id: &'static str, tab: DocTab) {
        self.doc_tabs.insert(id, tab);
    }

    pub(crate) fn navigate_to(&mut self, next: DemoPage, cx: &mut Context<Self>) {
        if self.page != next {
            self.nav_history.push(self.page);
            if self.nav_history.len() > 32 {
                self.nav_history.remove(0);
            }
            self.page = next;
            if let Some(gk) = next.group_key()
                && !self.nav_expanded_groups.iter().any(|g| g == gk)
            {
                self.nav_expanded_groups.push(gk.to_string());
            }
            self.close_popovers(cx);
            self.scroll.set_offset(point(px(0.0), px(0.0)));
            cx.notify();
        }
    }

    pub(crate) fn go_back(&mut self, cx: &mut Context<Self>) {
        if let Some(prev) = self.nav_history.pop() {
            self.page = prev;
            if let Some(gk) = prev.group_key()
                && !self.nav_expanded_groups.iter().any(|g| g == gk)
            {
                self.nav_expanded_groups.push(gk.to_string());
            }
            self.close_popovers(cx);
            self.scroll.set_offset(point(px(0.0), px(0.0)));
            cx.notify();
        }
    }

    pub(crate) fn push_toast(
        &mut self,
        severity: InfoBarSeverity,
        title: impl Into<String>,
        content: impl Into<String>,
        cx: &mut Context<Self>,
    ) {
        self.push_toast_with_position(severity, title, content, None, cx);
    }

    pub(crate) fn push_toast_with_position(
        &mut self,
        severity: InfoBarSeverity,
        title: impl Into<String>,
        content: impl Into<String>,
        position_override: Option<InfoBarPosition>,
        cx: &mut Context<Self>,
    ) {
        let t = self.theme();
        let dur = t.toast.duration_ms;
        self.toasts
            .push_with_theme(t, severity, title, content, position_override);
        if let Some(ms) = dur {
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(ms + 40))
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if app.toasts.prune_expired() {
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    pub(crate) fn add_tag_item(&mut self, tag: String) {
        if let Some(max) = self.tags_cfg.max_tags
            && self.tags_input_items.len() >= max
        {
            return;
        }
        if !self.tags_cfg.allow_duplicates
            && self
                .tags_input_items
                .iter()
                .any(|e| e.eq_ignore_ascii_case(&tag))
        {
            return;
        }
        self.tags_input_items.push(tag);
    }
}
