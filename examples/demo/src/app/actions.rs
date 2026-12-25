use super::DemoApp;
use crate::pages::combobox::demo_autocomplete_catalog;
use gpui::*;
use gpui_fluent_widgets::prelude::*;
use std::time::Duration;

impl DemoApp {
    pub(crate) fn trigger_autocomplete_search(&mut self, query: String, cx: &mut Context<Self>) {
        self.ac_debounce_seq = self.ac_debounce_seq.wrapping_add(1);
        let seq = self.ac_debounce_seq;
        if !self.ac_cfg.async_mode {
            self.ac_cfg.loading = false;
            cx.notify();
            return;
        }
        let debounce_ms = self.ac_cfg.debounce_ms;
        self.ac_cfg.loading = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            if debounce_ms > 0 {
                cx.background_executor()
                    .timer(Duration::from_millis(debounce_ms))
                    .await;
            }
            // Abort if a newer keystroke superseded this request
            let still_current = this
                .read_with(cx, |app, _| app.ac_debounce_seq == seq)
                .unwrap_or(false);
            if !still_current {
                return;
            }
            // Simulate asynchronous remote search latency
            cx.background_executor()
                .timer(Duration::from_millis(200))
                .await;
            let q = query.trim().to_lowercase();
            let results: Vec<ComboboxOption> = demo_autocomplete_catalog()
                .into_iter()
                .filter(|o| {
                    q.is_empty()
                        || o.label.to_lowercase().contains(&q)
                        || o.value.to_lowercase().contains(&q)
                        || o.description
                            .as_deref()
                            .is_some_and(|d| d.to_lowercase().contains(&q))
                })
                .collect();
            let _ = this.update(cx, |app, cx| {
                if app.ac_debounce_seq == seq {
                    app.ac_async_results = results;
                    app.ac_cfg.loading = false;
                    app.ac_search_count += 1;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn start_state_tooltip_task(&mut self, cx: &mut Context<Self>) {
        if self.state_tip_running {
            return;
        }
        self.state_tip_running = true;
        self.state_tip_done = false;
        self.state_tip_progress = None; // Phase 1: indeterminate spinning ring
        cx.notify();
        cx.spawn(async move |this, cx| {
            // Phase 1: Indeterminate preparation (1.2s)
            cx.background_executor()
                .timer(Duration::from_millis(1200))
                .await;
            let ok = this
                .update(cx, |app, cx| {
                    if !app.state_tip_running {
                        return false;
                    }
                    app.state_tip_progress = Some(0.05);
                    cx.notify();
                    true
                })
                .unwrap_or(false);
            if !ok {
                return;
            }
            // Phase 2: Determinate progress 5% -> 100%
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(90))
                    .await;
                let keep = this
                    .update(cx, |app, cx| {
                        if !app.state_tip_running {
                            return false;
                        }
                        let next = (app.state_tip_progress.unwrap_or(0.0) + 0.06).min(1.0);
                        app.state_tip_progress = Some(next);
                        if next >= 1.0 {
                            app.state_tip_running = false;
                            app.state_tip_done = true;
                        }
                        cx.notify();
                        app.state_tip_running
                    })
                    .unwrap_or(false);
                if !keep {
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn toggle_determinate_demo(&mut self, cx: &mut Context<Self>) {
        if self.det_running {
            self.det_running = false;
            cx.notify();
            return;
        }
        self.det_running = true;
        if self.progress_val >= 0.99 {
            self.progress_val = 0.0;
        }
        cx.notify();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
                let keep = this
                    .update(cx, |app, cx| {
                        if !app.det_running {
                            return false;
                        }
                        app.progress_val = (app.progress_val + 0.025).min(1.0);
                        if app.progress_val >= 1.0 {
                            app.det_running = false;
                        }
                        cx.notify();
                        app.det_running
                    })
                    .unwrap_or(false);
                if !keep {
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn start_button_progress(&mut self, cx: &mut Context<Self>) {
        if self.btn_running {
            return;
        }
        self.btn_running = true;
        self.btn_progress = 0.0;
        cx.notify();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(65))
                    .await;
                let keep = this
                    .update(cx, |app, cx| {
                        app.btn_progress = (app.btn_progress + 0.08).min(1.0);
                        if app.btn_progress >= 1.0 {
                            app.btn_running = false;
                            app.push_toast(
                                InfoBarSeverity::Success,
                                "Upload complete",
                                "Artifact bundle finished uploading.",
                                cx,
                            );
                        }
                        cx.notify();
                        app.btn_running
                    })
                    .unwrap_or(false);
                if !keep {
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn pick_native_file(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose a file".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(p) = paths.first()
            {
                let disp = p.display().to_string();
                let _ = this.update(cx, |app, cx| {
                    app.file_path = disp.clone();
                    app.push_toast(InfoBarSeverity::Success, "File selected", disp, cx);
                });
            }
        })
        .detach();
    }

    pub(crate) fn pick_native_folder(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Choose a folder".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(p) = paths.first()
            {
                let disp = p.display().to_string();
                let _ = this.update(cx, |app, cx| {
                    app.folder_path = disp.clone();
                    app.push_toast(InfoBarSeverity::Success, "Folder selected", disp, cx);
                });
            }
        })
        .detach();
    }

    pub(crate) fn add_watched_folder_native(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Add watched folder".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(p) = paths.first()
            {
                let disp = p.display().to_string();
                let _ = this.update(cx, |app, cx| {
                    if !app.folders.iter().any(|f| f == &disp) {
                        app.folders.push(disp.clone());
                        app.push_toast(InfoBarSeverity::Success, "Folder added", disp, cx);
                    }
                });
            }
        })
        .detach();
    }

    pub(crate) fn send_chat_message(&mut self, cx: &mut Context<Self>) {
        let txt = self.chat_input.read(cx).value().trim().to_string();
        if txt.is_empty() {
            return;
        }
        self.chat_messages.push(ChatMessage {
            role: ChatRole::User,
            sender: "You".into(),
            content: txt,
            code_block: None,
            streaming: false,
        });
        self.chat_input.update(cx, |i, cx| i.set_value("", cx));
        cx.notify();
    }
}
