use super::DemoApp;
use crate::pages::combobox::{
    demo_autocomplete_catalog, demo_cascader_tree, demo_combobox_options,
    demo_plain_combobox_options, demo_tree_select_nodes,
};
use crate::routes::ActivePopover;
use gpui::*;
use gpui_fluent_widgets::prelude::*;

impl DemoApp {
    pub(super) fn render_popup_content(
        &mut self,
        kind: ActivePopover,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = self.theme();
        match kind {
            ActivePopover::RoundMenu | ActivePopover::SplitBtnMenu => {
                self.render_round_menu_popup(t, cx)
            }
            ActivePopover::Flyout => self.render_flyout_popup(t, cx),
            ActivePopover::TeachingTip => self.render_teaching_tip_popup(t, cx),
            ActivePopover::CmdOverflow => self.render_cmd_overflow_popup(t, cx),
            ActivePopover::SpinPresets => self.render_spin_presets_popup(t, cx),
            ActivePopover::Calendar => self.render_calendar_popup(t, cx),
            ActivePopover::PickerPanel => self.render_picker_panel_popup(t, cx),
            ActivePopover::TimePickerPanel => self.render_time_picker_popup(t, cx),
            ActivePopover::ColorDialog => self.render_color_dialog_popup(t, cx),
            ActivePopover::ColorPalette => self.render_color_palette_popup(t, cx),
            ActivePopover::Volume => self.render_volume_popup(t, cx),
            ActivePopover::FluentPopover => self.render_fluent_popover_popup(t, cx),
            ActivePopover::Autocomplete => {
                let q = self.autocomplete_input.read(cx).value().to_string();
                let opts = if self.ac_cfg.async_mode {
                    self.ac_async_results.clone()
                } else {
                    demo_autocomplete_catalog()
                };
                fluent_autocomplete_dropdown(
                    t,
                    "ac-pop",
                    &opts,
                    &q,
                    &self.ac_cfg,
                    cx.listener(|this, val: &String, _, cx| {
                        let lbl = demo_autocomplete_catalog()
                            .into_iter()
                            .find(|o| &o.value == val)
                            .map(|o| o.label)
                            .unwrap_or_else(|| val.clone());
                        this.autocomplete_input
                            .update(cx, |i, cx| i.set_value(lbl, cx));
                        this.close_popovers(cx);
                        cx.notify();
                    }),
                )
                .into_any_element()
            }
            ActivePopover::Cascader => {
                let nodes = demo_cascader_tree();
                fluent_cascader_dropdown(
                    t,
                    "casc-pop",
                    &nodes,
                    &self.cascader_state,
                    &self.cascader_cfg,
                    cx.listener(|this, (path, commit): &(Vec<String>, bool), _, cx| {
                        this.cascader_state.active_path = path.clone();
                        if *commit {
                            this.cascader_state.selected_path = path.clone();
                            let is_leaf = {
                                let tree = demo_cascader_tree();
                                let mut cur = tree.as_slice();
                                let mut leaf = true;
                                for seg in path {
                                    if let Some(n) = cur.iter().find(|n| &n.value == seg) {
                                        leaf = n.children.is_empty();
                                        cur = &n.children;
                                    }
                                }
                                leaf
                            };
                            if is_leaf {
                                this.close_popovers(cx);
                            }
                        }
                        cx.notify();
                    }),
                )
                .into_any_element()
            }
            ActivePopover::ComboboxPrimitive => {
                let opts = demo_plain_combobox_options();
                combobox_dropdown(
                    t,
                    None,
                    None,
                    combobox_options_list(
                        t,
                        "cbprim-pop",
                        &opts,
                        std::slice::from_ref(&self.cb_prim_selected),
                        self.cb_state.active_index,
                        self.cb_check_pos,
                        220.0,
                        "Nothing found",
                        cx.listener(|this, val: &String, _, cx| {
                            this.cb_prim_selected = val.clone();
                            this.close_popovers(cx);
                            cx.notify();
                        }),
                    ),
                    None,
                )
                .into_any_element()
            }
            ActivePopover::ComboboxRich => {
                let opts = demo_combobox_options();
                combobox_dropdown(
                    t,
                    None,
                    Some(combobox_header(t, "Languages & Runtimes").into_any_element()),
                    combobox_options_list(
                        t,
                        "cbrich-pop",
                        &opts,
                        std::slice::from_ref(&self.cb_rich_selected),
                        self.cb_state.active_index,
                        self.cb_check_pos,
                        220.0,
                        "Nothing found",
                        cx.listener(|this, val: &String, _, cx| {
                            this.cb_rich_selected = val.clone();
                            this.close_popovers(cx);
                            cx.notify();
                        }),
                    ),
                    Some(
                        combobox_footer(t, "Rich options with icons, groups & subtitles")
                            .into_any_element(),
                    ),
                )
                .into_any_element()
            }
            ActivePopover::ComboboxPopover => {
                let q = self.cb_popover_search.read(cx).value().to_string();
                let opts = demo_combobox_options();
                combobox_popover_dropdown(
                    t,
                    "cbpop-dd",
                    self.cb_popover_search.clone(),
                    &opts,
                    &q,
                    self.cb_popover_selected.as_deref(),
                    Some("Grouped Technologies"),
                    Some("Search lives inside the dropdown popover"),
                    self.cb_check_pos,
                    cx.listener(|this, val: &String, _, cx| {
                        this.cb_popover_selected = Some(val.clone());
                        this.cb_popover_search
                            .update(cx, |i, cx| i.set_value("", cx));
                        this.close_popovers(cx);
                        cx.notify();
                    }),
                )
                .into_any_element()
            }
            ActivePopover::MultiSelect => {
                let q = self.ms_search_input.read(cx).value().to_string();
                let opts = demo_combobox_options();
                fluent_multi_select_dropdown(
                    t,
                    "ms-pop",
                    &opts,
                    &self.ms_selected,
                    &q,
                    &self.ms_cfg,
                    cx.listener(|this, val: &String, _, cx| {
                        if let Some(pos) = this.ms_selected.iter().position(|v| v == val) {
                            this.ms_selected.remove(pos);
                        } else if this
                            .ms_cfg
                            .max_values
                            .is_none_or(|m| this.ms_selected.len() < m)
                        {
                            this.ms_selected.push(val.clone());
                        }
                        cx.notify();
                    }),
                )
                .into_any_element()
            }
            ActivePopover::Select => {
                let q = self.select_search.read(cx).value().to_string();
                let opts = demo_combobox_options();
                fluent_select_dropdown(
                    t,
                    "sel-pop",
                    &opts,
                    self.select_value.as_deref(),
                    &self.select_cfg,
                    Some(self.select_search.clone().into_any_element()),
                    &q,
                    cx.listener(|this, val: &String, _, cx| {
                        if this.select_cfg.allow_deselect
                            && this.select_value.as_deref() == Some(val.as_str())
                        {
                            this.select_value = None;
                        } else {
                            this.select_value = Some(val.clone());
                        }
                        this.select_search.update(cx, |i, cx| i.set_value("", cx));
                        this.close_popovers(cx);
                        cx.notify();
                    }),
                )
                .into_any_element()
            }
            ActivePopover::TagsInput => {
                let q = self.tags_field.read(cx).value().to_string();
                let suggs: Vec<String> = [
                    "rust",
                    "gpui",
                    "fluent",
                    "winui",
                    "directx",
                    "windows11",
                    "virtualized",
                    "table",
                ]
                .iter()
                .map(|s| (*s).to_string())
                .collect();
                fluent_tags_input_dropdown(
                    t,
                    "tags-pop",
                    &suggs,
                    &self.tags_input_items,
                    &q,
                    &self.tags_cfg,
                    cx.listener(|this, tag: &String, _, cx| {
                        this.add_tag_item(tag.clone());
                        this.tags_field.update(cx, |i, cx| i.set_value("", cx));
                        cx.notify();
                    }),
                )
                .into_any_element()
            }
            ActivePopover::TreeSelect => {
                let q = self.tree_select_search.read(cx).value().to_string();
                let nodes = demo_tree_select_nodes();
                fluent_tree_select_dropdown(
                    t,
                    "ts-pop",
                    &nodes,
                    &self.tree_select_state,
                    &self.ts_cfg,
                    Some(self.tree_select_search.clone().into_any_element()),
                    &q,
                    cx.listener(|this, val: &String, _, cx| {
                        this.tree_select_state.toggle_expand(val);
                        cx.notify();
                    }),
                    cx.listener(|this, val: &String, _, cx| {
                        let multi = this.ts_cfg.multiple;
                        this.tree_select_state.toggle_select(val, multi);
                        if !multi {
                            this.close_popovers(cx);
                        }
                        cx.notify();
                    }),
                )
                .into_any_element()
            }
        }
    }
}
