use std::time::Duration;

use rune::{Drag, El, Phase, Tx, el, icon, row, text};
use yc_app::api::MeetingDetail;

use crate::format;
use crate::state::{Playback, State, WAVE_BARS, speaker_slot};
use crate::theme::{Ui, fonts, icons, quick};

const WAVE_HEIGHT: f32 = 28.0;
const REST: f32 = 4.0;
const SWING: f32 = 21.0;

pub fn view(s: &State, detail: &MeetingDetail, ui: Ui) -> El {
    let playback = &s.meeting.playback;
    let clock = |ms| format::clock(Duration::from_millis(ms));
    let speed = match playback.speed() {
        1.5 => ui.tr("1,5×", "1.5×"),
        2.0 => "2×",
        _ => "1×",
    };
    row()
        .key("player")
        .w_full()
        .max_w(600.0)
        .h(44.0)
        .px(6.0)
        .gap(10.0)
        .center_y()
        .radius(22.0)
        .fill(ui.c.dock)
        .border(1.0, ui.c.border)
        .backdrop_blur(16.0)
        .shadow(12.0, 30.0, ui.c.shadow)
        .child(play_button(playback, ui))
        .child(
            row()
                .child(text(clock(playback.at_ms)).font(fonts::mono(12.0, 400.0)))
                .child(
                    text(format!(" / {}", clock(playback.length_ms)))
                        .font(fonts::mono(12.0, 400.0))
                        .color(ui.c.muted),
                ),
        )
        .child(wave(playback, detail, ui))
        .child(
            el().key("speed")
                .role("button")
                .label(ui.tr("Скорость", "Speed"))
                .focusable(true)
                .w(44.0)
                .h(30.0)
                .center()
                .radius(10.0)
                .hover_fill(ui.c.surface_2)
                .hover_motion(quick(), quick())
                .on_press(|s: &mut State| s.cycle_speed())
                .child(text(speed).font(fonts::sans(12.0, 600.0)).color(ui.c.muted)),
        )
}

fn play_button(playback: &Playback, ui: Ui) -> El {
    let (label, glyph) = if playback.playing {
        (ui.tr("Пауза", "Pause"), &icons::PAUSE)
    } else {
        (ui.tr("Слушать", "Play"), &icons::PLAY)
    };
    el().key("play")
        .role("button")
        .label(label)
        .focusable(true)
        .size(32.0, 32.0)
        .shrink_by(0.0)
        .center()
        .radius(16.0)
        .fill(ui.c.accent)
        .press_scale(0.94)
        .on_press(|s: &mut State| s.toggle_playback())
        .child(icon(glyph, 12.0).color(ui.c.on_accent))
}

fn wave(playback: &Playback, detail: &MeetingDetail, ui: Ui) -> El {
    let progress = playback.progress();
    let length = playback.length_ms;
    let mut turn = 0;
    let bars = (0..WAVE_BARS).map(|bar| {
        let middle = (bar as f32 + 0.5) / WAVE_BARS as f32;
        let at = (f64::from(middle) * length as f64) as u64;
        while detail
            .turns
            .get(turn + 1)
            .is_some_and(|next| next.start_ms <= at)
        {
            turn += 1;
        }
        let slot = detail
            .turns
            .get(turn)
            .map_or(4, |turn| speaker_slot(&turn.speaker));
        let level = playback.levels.get(bar).copied().unwrap_or(0.0);
        el().grow(1.0)
            .flex_basis(0.0)
            .min_w(1.0)
            .h(REST + level * SWING)
            .radius(1.5)
            .fill(ui.c.speakers[slot])
            .opacity(if middle <= progress { 1.0 } else { 0.28 })
    });
    row()
        .key("wave")
        .role("slider")
        .label(ui.tr("Перемотать запись", "Seek"))
        .focusable(true)
        .grow(1.0)
        .flex_basis(0.0)
        .min_w(80.0)
        .h(WAVE_HEIGHT)
        .gap(2.0)
        .center_y()
        .on_drag(move |s: &mut State, drag: &mut Drag, _: &mut Tx| {
            let at = (drag.x / drag.w.max(1.0)).clamp(0.0, 1.0);
            let at_ms = (f64::from(at) * length as f64) as u64;
            if drag.phase == Phase::Up {
                s.seek(at_ms);
            } else {
                s.meeting.playback.scrub(at_ms);
            }
        })
        .on_step(|s: &mut State, by, _: &mut Tx| {
            let at = s.meeting.playback.at_ms;
            s.seek(at.saturating_add_signed(i64::from(by) * 5_000));
        })
        .children(bars)
        .child(
            row()
                .key("head")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .inert()
                .child(el().grow(progress).flex_basis(0.0))
                .child(el().w(2.0).h(WAVE_HEIGHT).radius(1.0).fill(ui.c.text))
                .child(el().grow(1.0 - progress).flex_basis(0.0)),
        )
}
