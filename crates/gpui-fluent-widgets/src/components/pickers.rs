use super::buttons::{ButtonVariant, push_button};
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::*;
use std::path::PathBuf;

/// Opens the native OS file chooser dialog via GPUI and invokes `on_picked` with the chosen path.
pub fn pick_file_async<V: 'static>(
    prompt: impl Into<SharedString>,
    cx: &mut Context<V>,
    on_picked: impl FnOnce(&mut V, PathBuf, &mut Context<V>) + 'static,
) {
    let rx = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: false,
        prompt: Some(prompt.into()),
    });
    cx.spawn(async move |this, cx| {
        if let Ok(Ok(Some(mut paths))) = rx.await
            && let Some(path) = paths.pop()
        {
            let _ = this.update(cx, |view, cx| {
                on_picked(view, path, cx);
            });
        }
    })
    .detach();
}

/// Opens the native OS folder chooser dialog via GPUI and invokes `on_picked` with the chosen directory.
pub fn pick_folder_async<V: 'static>(
    prompt: impl Into<SharedString>,
    cx: &mut Context<V>,
    on_picked: impl FnOnce(&mut V, PathBuf, &mut Context<V>) + 'static,
) {
    let rx = cx.prompt_for_paths(PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some(prompt.into()),
    });
    cx.spawn(async move |this, cx| {
        if let Ok(Ok(Some(mut paths))) = rx.await
            && let Some(path) = paths.pop()
        {
            let _ = this.update(cx, |view, cx| {
                on_picked(view, path, cx);
            });
        }
    })
    .detach();
}

/// Formats a `PathBuf` with clean forward slashes for display in Fluent path inputs.
pub fn display_path(path: &std::path::Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Single-file picker control row displaying the selected file path and browse button.
pub fn file_picker_row(
    t: FluentTheme,
    id: impl Into<ElementId>,
    path_label: impl Into<SharedString>,
    button_label: impl Into<SharedString>,
    on_browse: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .h(px(30.0))
                .px(px(10.0))
                .rounded(px(5.0))
                .bg(t.bg_input)
                .border_1()
                .border_color(t.border_control)
                .flex()
                .items_center()
                .gap(px(7.0))
                .child(fluent_icon("file", 13.0, t.text_muted))
                .child(
                    div()
                        .text_xs()
                        .text_color(t.text_primary)
                        .truncate()
                        .child(path_label.into()),
                ),
        )
        .child(push_button(
            t,
            id,
            button_label,
            ButtonVariant::Standard,
            on_browse,
        ))
}

/// Folder picker control row displaying the selected folder path and browse button.
pub fn folder_picker_row(
    t: FluentTheme,
    id: impl Into<ElementId>,
    path_label: impl Into<SharedString>,
    button_label: impl Into<SharedString>,
    on_browse: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .h(px(30.0))
                .px(px(10.0))
                .rounded(px(5.0))
                .bg(t.bg_input)
                .border_1()
                .border_color(t.border_control)
                .flex()
                .items_center()
                .gap(px(7.0))
                .child(fluent_icon("folder", 13.0, t.text_muted))
                .child(
                    div()
                        .text_xs()
                        .text_color(t.text_primary)
                        .truncate()
                        .child(path_label.into()),
                ),
        )
        .child(push_button(
            t,
            id,
            button_label,
            ButtonVariant::Standard,
            on_browse,
        ))
}

/// Formats a GPUI `KeyDownEvent` into a normalized hotkey string like `"Ctrl+Shift+Space"`.
pub fn format_recorded_keystroke(ev: &KeyDownEvent) -> Option<String> {
    let raw_key = ev.keystroke.key.as_str();
    let lower = raw_key.to_lowercase();
    if matches!(
        lower.as_str(),
        "control" | "shift" | "alt" | "super" | "meta" | "win" | "command"
    ) {
        return None;
    }
    let mut parts: Vec<String> = Vec::new();
    if ev.keystroke.modifiers.control {
        parts.push("Ctrl".into());
    }
    if ev.keystroke.modifiers.alt {
        parts.push("Alt".into());
    }
    if ev.keystroke.modifiers.shift {
        parts.push("Shift".into());
    }
    if ev.keystroke.modifiers.platform {
        parts.push("Meta".into());
    }
    let key_lbl = match lower.as_str() {
        "space" | " " => "Space".into(),
        "escape" => "Esc".into(),
        "enter" | "return" => "Enter".into(),
        "tab" => "Tab".into(),
        "backspace" => "Backspace".into(),
        other if other.starts_with('f') && other.len() <= 3 => other.to_uppercase(),
        other if other.len() == 1 => other.to_uppercase(),
        other => other.to_string(),
    };
    parts.push(key_lbl);
    Some(parts.join("+"))
}

/// Interactive shortcut capture widget for capturing keyboard shortcut strings.
pub fn shortcut_picker(
    t: FluentTheme,
    id: impl Into<ElementId>,
    shortcut: impl Into<SharedString>,
    recording: bool,
    on_toggle_record: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let text = if recording {
        SharedString::from("Press keys...")
    } else {
        shortcut.into()
    };
    div()
        .id(id)
        .h(px(30.0))
        .min_w(px(148.0))
        .px(px(10.0))
        .rounded(px(5.0))
        .bg(t.bg_input)
        .border_1()
        .border_color(if recording {
            t.accent
        } else {
            t.border_control
        })
        .flex()
        .items_center()
        .gap(px(8.0))
        .cursor_pointer()
        .hover(move |s| s.border_color(t.accent))
        .on_click(on_toggle_record)
        .child(fluent_icon(
            "keyboard",
            13.0,
            if recording {
                t.accent
            } else {
                t.text_secondary
            },
        ))
        .child(
            div()
                .text_xs()
                .font_weight(if recording {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if recording { t.accent } else { t.text_primary })
                .child(text),
        )
}
