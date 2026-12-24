use crate::doc_kit::{ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ===========================================================================
// 9. MEDIA PLAYER PAGE
// ===========================================================================
pub(crate) fn render_media_player_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let tracks = [
        ("Midnight Tokyo Lo-Fi", "Synthwave Collective", 214u64),
        ("Fluent Horizons", "Ambient Studio", 186u64),
        ("DirectX Groove", "Rust Audio Lab", 248u64),
    ];
    let (title, artist, dur) = tracks[app.track_idx % tracks.len()];
    let code = format!(
        r#"standard_media_play_bar(
    t, "player", {}, {}, {}, {}, {:.2},
    on_action, on_seek, on_volume,
)"#,
        app.playing, app.muted, app.position_secs, dur, app.volume
    );

    let typical_code = r#"popover_anchor(
    &self.popups.anchors,
    "volume",
    standard_media_play_bar(
        t, "audio-bar", self.playing, self.muted,
        self.position_secs, self.duration_secs, self.volume,
        on_transport_action, on_seek, on_volume,
    ),
)"#;

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary)
                .child(format!("{title} — {artist}")),
        )
        .child(popover_anchor(
            &app.popups.anchors,
            ActivePopover::Volume.anchor_key(),
            standard_media_play_bar(
                t,
                "demo-player",
                app.playing,
                app.muted,
                app.position_secs,
                dur,
                app.volume,
                {
                    let ent = cx.entity().clone();
                    move |act: &'static str, win, cx| {
                        ent.update(cx, |this, cx| match act {
                            "play" => {
                                this.playing = !this.playing;
                                cx.notify();
                            }
                            "prev" => {
                                this.track_idx = this.track_idx.wrapping_add(2) % 3;
                                this.position_secs = 0;
                                cx.notify();
                            }
                            "next" => {
                                this.track_idx = (this.track_idx + 1) % 3;
                                this.position_secs = 0;
                                cx.notify();
                            }
                            "mute" | "volume" => {
                                this.toggle_popover(ActivePopover::Volume, win, cx);
                            }
                            _ => {}
                        });
                    }
                },
                cx.listener(move |this, frac: &f32, _, cx| {
                    this.position_secs = (*frac * dur as f32).round() as u64;
                    cx.notify();
                }),
                cx.listener(|this, v: &f32, _, cx| {
                    this.volume = *v;
                    if *v > 0.01 {
                        this.muted = false;
                    }
                    cx.notify();
                }),
            ),
        ));

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "MEDIA & CHARTS",
            "MediaPlayer",
            "Fluent audio/video playback bar with interactive timeline scrubber, track switching, and floating volume slider.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "md-player",
                title: "standard_media_play_bar & volume_view",
                qt_equiv: "StandardMediaPlayBar / SimpleMediaPlayBar",
                summary: "Live ticking playback state with seek bar and anchored volume popup.",
                props: &[
                    PropDoc::new("playing", "bool", "false", "Switches Play/Pause button and ticks position."),
                    PropDoc::new("volume / muted", "f32 / bool", "0.75", "Volume slider inside popup."),
                ],
                style_tokens: &[StyleTokenDoc::color("t.accent", t.accent, "Playback progress & play button")],
                style_notes: &["Click the speaker icon to open the floating volume slider popup."],
                code,
                typical_code,
            },
            preview,
            None,
        ))
}
