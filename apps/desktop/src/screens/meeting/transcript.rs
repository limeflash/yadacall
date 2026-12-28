use std::borrow::Cow;
use std::ops::Range;
use std::time::Duration;

use rune::{
    DecorationStyle, El, LoopSpec, Span, TextDecoration, TextHighlight, Tx, col, el, icon, row,
    spacer, text, text_input,
};
use yc_app::api::MeetingDetail;
use yc_core::meeting::Bookmark;
use yc_core::transcript::{SPEAKER_ME, Turn};

use crate::components::avatar::avatar;
use crate::components::controls::{field_box, icon_button, tiny_button};
use crate::format;
use crate::state::{RowKind, SEARCH_FIELD, Search, State, speaker_name};
use crate::theme::{Ui, fonts, icons, quick};

const TURN: rune::TextStyle = fonts::sans(14.0, 400.0).lh(21.7);
const ESTIMATED_ROW: f32 = 92.0;
const GAP: f32 = 12.0;

pub fn view(s: &State, detail: &MeetingDetail, ui: Ui) -> El {
    let page = col().key("transcript").w_full();
    let page = match &s.meeting.search {
        Some(search) => page.child(search_bar(search, ui)),
        None => page,
    };
    if detail.turns.is_empty() {
        return page.child(
            text(ui.tr(
                "В этом звонке не нашлось речи",
                "No speech found in this call",
            ))
            .font(fonts::BODY)
            .color(ui.c.muted),
        );
    }
    page.child(
        col()
            .key("turns")
            .w_full()
            .selection_group(true)
            .virtual_rows(
                s.meeting.rows.len(),
                ESTIMATED_ROW,
                |s: &State, i| Cow::Borrowed(s.meeting.rows[i].key.as_str()),
                move |s: &State, i| {
                    let Some(detail) = &s.meeting.detail else {
                        return el();
                    };
                    let line = match s.meeting.rows[i].kind {
                        RowKind::Turn(turn) => bubble(s, detail, turn, ui),
                        RowKind::Mark(mark) => bookmark(s, &detail.meeting.bookmarks[mark], ui),
                    };
                    col().w_full().pb(GAP).child(line)
                },
            ),
    )
}

fn bubble(s: &State, detail: &MeetingDetail, index: usize, ui: Ui) -> El {
    let turn = &detail.turns[index];
    let mine = turn.speaker == SPEAKER_ME;
    let known = s
        .meeting
        .voice(&turn.speaker)
        .is_some_and(|voice| voice.name.is_some());
    let name = speaker_name(&detail.meeting, &turn.speaker, ui.lang).filter(|_| known);
    let heard = s.meeting.playback.heard(turn);
    let card = col()
        .shrink()
        .min_w(0.0)
        .gap(2.0)
        .px(14.0)
        .pt(if mine { 10.0 } else { 9.0 })
        .pb(8.0)
        .border(
            1.0,
            if heard.is_some() {
                ui.c.accent_line
            } else {
                ui.c.border.alpha(0.0)
            },
        );
    let words = words(s, turn, index, heard, ui);
    let foot = foot(turn, heard.is_some(), ui);
    let line = row().w_full().hover_group();
    if mine {
        return line.pl(64.0).child(spacer()).child(
            card.fill(ui.c.accent_soft)
                .corners([18.0, 18.0, 6.0, 18.0])
                .child(words)
                .child(foot),
        );
    }
    let card = card.fill(ui.c.surface_2).corners([18.0, 18.0, 18.0, 6.0]);
    let card = match &name {
        Some(name) => card.child(speaker(name, ui)),
        None => card.border(1.0, ui.c.faint).border_dash(3.0, 3.0).child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    text(ui.tr("Гость", "Guest"))
                        .font(fonts::sans(12.0, 600.0))
                        .color(ui.c.muted),
                )
                .child(tiny_button(
                    ui,
                    "who",
                    ui.tr("кто это?", "who is it?"),
                    |s, _| {
                        s.open_naming();
                    },
                )),
        ),
    };
    line.pr(64.0)
        .gap(9.0)
        .items_end()
        .child(avatar(ui, &turn.speaker, name.as_deref(), 28.0))
        .child(card.child(words).child(foot))
}

fn speaker(name: &str, ui: Ui) -> El {
    text(name.to_owned())
        .key("speaker")
        .role("button")
        .focusable(true)
        .self_start()
        .font(fonts::sans(12.0, 600.0))
        .color(ui.c.muted)
        .text_decoration(
            TextDecoration::underline(0..name.len())
                .style(DecorationStyle::Dashed)
                .color(ui.c.faint)
                .thickness(1.0)
                .offset(3.0),
        )
        .on_press(|s: &mut State| s.open_naming())
}

fn words(s: &State, turn: &Turn, index: usize, heard: Option<usize>, ui: Ui) -> El {
    let mut body = text(turn.text.clone())
        .key("words")
        .font(TURN)
        .wrap()
        .selectable(true);
    if let Some(heard) = heard {
        body = body.spans(vec![Span::new(heard, turn.text.len()).color(ui.c.muted)]);
    }
    if let Some(search) = &s.meeting.search {
        let current = search.hits.get(search.at) == Some(&index);
        let paint = if current { ui.c.sand } else { ui.c.sand_soft };
        let ink = if current { ui.c.bg } else { ui.c.sand };
        body = body.text_highlights(
            matches(&turn.text, search.query.text.trim())
                .into_iter()
                .map(|range| TextHighlight::new(range, paint).color(ink)),
        );
    }
    let mut from = 0;
    for fix in &turn.corrections {
        let Some(at) = turn.text[from..].find(&fix.replacement).map(|at| at + from) else {
            continue;
        };
        from = at + fix.replacement.len();
        let was = format!("{} {}", ui.tr("Расслышала как", "Heard as"), fix.original);
        body = body.text_help(at..from, was).text_decoration(
            TextDecoration::underline(at..from)
                .style(DecorationStyle::Dotted)
                .color(ui.c.faint),
        );
    }
    body
}

/// Where `query` occurs in `text`, letter case aside.
fn matches(text: &str, query: &str) -> Vec<Range<usize>> {
    let query: Vec<char> = query.chars().flat_map(char::to_lowercase).collect();
    if query.is_empty() {
        return Vec::new();
    }
    let letters: Vec<(usize, usize, char)> = text
        .char_indices()
        .flat_map(|(at, c)| {
            c.to_lowercase()
                .map(move |low| (at, at + c.len_utf8(), low))
        })
        .collect();
    let mut found = Vec::new();
    let mut at = 0;
    while at + query.len() <= letters.len() {
        let window = &letters[at..at + query.len()];
        if window
            .iter()
            .map(|letter| letter.2)
            .eq(query.iter().copied())
        {
            found.push(window[0].0..window[query.len() - 1].1);
            at += query.len();
        } else {
            at += 1;
        }
    }
    found
}

fn foot(turn: &Turn, playing: bool, ui: Ui) -> El {
    let at_ms = turn.start_ms;
    let here = ui.tr("Закладка здесь", "Bookmark here");
    row()
        .self_end()
        .gap(6.0)
        .center_y()
        .children(playing.then(|| equalizer(ui)))
        .child(
            el().key("mark-here")
                .role("button")
                .label(here)
                .help(here)
                .focusable(true)
                .size(16.0, 16.0)
                .center()
                .group_opacity(0.0, 1.0)
                .on_press(move |s: &mut State| s.add_mark(at_ms, None))
                .child(icon(&icons::BOOKMARK, 11.0).color(ui.c.muted)),
        )
        .child(
            text(format::clock(Duration::from_millis(at_ms)))
                .key("time")
                .role("button")
                .label(ui.tr("Слушать отсюда", "Play from here"))
                .focusable(true)
                .font(fonts::mono(11.0, 400.0))
                .color(ui.c.muted)
                .on_press(move |s: &mut State| s.play_from(at_ms)),
        )
}

fn equalizer(ui: Ui) -> El {
    row()
        .key("equalizer")
        .h(10.0)
        .gap(2.0)
        .items_end()
        .a11y_hidden()
        .children([0.0, 0.2, 0.4].map(|delay| {
            el().w(2.0)
                .h(9.0)
                .radius(1.0)
                .fill(ui.c.accent_text)
                .looping(LoopSpec::opacity(0.7, delay, 0.25, 1.0))
        }))
}

fn bookmark(s: &State, mark: &Bookmark, ui: Ui) -> El {
    let at = format::clock(Duration::from_millis(mark.at_ms));
    let pill = row()
        .h(24.0)
        .px(10.0)
        .gap(6.0)
        .center_y()
        .radius(12.0)
        .fill(ui.c.sand_soft)
        .child(icon(&icons::BOOKMARK, 12.0).color(ui.c.sand));
    let editing = s.meeting.mark.as_ref().filter(|(id, _)| *id == mark.id);
    let pill = if let Some((_, label)) = editing {
        pill.child(
            text_input(label, fonts::CAPTION)
                .key("mark-field")
                .label(ui.tr("Название закладки", "Bookmark name"))
                .single_line()
                .placeholder(
                    ui.tr("О чём эта закладка", "What is this about"),
                    ui.c.muted,
                )
                .w(220.0)
                .on_edit_opt(|s: &mut State| s.meeting.mark.as_mut().map(|(_, label)| label))
                .on_submit(|s: &mut State, _| s.finish_mark())
                .on_focus_lost(|s: &mut State, _| s.finish_mark())
                .on_escape(|s: &mut State, _: &mut Tx| s.meeting.mark = None),
        )
    } else {
        let name = mark
            .label
            .as_deref()
            .unwrap_or(ui.tr("без названия", "untitled"));
        let (id, at_ms, gone) = (mark.id.clone(), mark.at_ms, mark.clone());
        let tool = |key: &'static str, label: &'static str, glyph| {
            el().key(key)
                .role("button")
                .label(label)
                .help(label)
                .focusable(true)
                .size(16.0, 16.0)
                .center()
                .group_opacity(0.0, 1.0)
                .child(icon(glyph, 11.0).color(ui.c.sand))
        };
        pill.hover_group()
            .child(
                text(format!(
                    "{at} · {}: {name}",
                    ui.tr("твоя закладка", "your bookmark")
                ))
                .key("play-mark")
                .role("button")
                .focusable(true)
                .font(fonts::CAPTION)
                .color(ui.c.sand)
                .max_w(400.0)
                .truncate()
                .on_press(move |s: &mut State| s.play_from(at_ms)),
            )
            .child(
                tool("rename-mark", ui.tr("Назвать", "Name it"), &icons::TEXT)
                    .on_press(move |s: &mut State, tx: &mut Tx| s.edit_mark(&id, tx)),
            )
            .child(
                tool("remove-mark", ui.tr("Удалить", "Delete"), &icons::CLOSE)
                    .on_press(move |s: &mut State| s.remove_mark(gone.clone())),
            )
    };
    row().w_full().justify_center().child(pill)
}

fn search_bar(search: &Search, ui: Ui) -> El {
    let count = if search.query.text.trim().is_empty() {
        String::new()
    } else if search.hits.is_empty() {
        ui.tr("нет", "none").to_owned()
    } else {
        format!("{} / {}", search.at + 1, search.hits.len())
    };
    let field = field_box(ui, 40.0)
        .hover_motion(quick(), quick())
        .child(icon(&icons::SEARCH, 14.0).color(ui.c.muted))
        .child(
            text_input(&search.query, fonts::SMALL)
                .key(SEARCH_FIELD)
                .label(ui.tr("Найти в расшифровке", "Find in transcript"))
                .single_line()
                .placeholder(
                    ui.tr("Найти в расшифровке", "Find in transcript"),
                    ui.c.muted,
                )
                .grow(1.0)
                .min_w(0.0)
                .on_edit_opt(|s: &mut State| {
                    s.meeting.search.as_mut().map(|search| &mut search.query)
                })
                .on_input_change(|s: &mut State, tx: &mut Tx| s.search_changed(tx))
                .on_submit(|s: &mut State, tx: &mut Tx| s.step_hit(1, tx))
                .on_escape(|s: &mut State, _: &mut Tx| s.meeting.search = None),
        )
        .child(text(count).font(fonts::mono(11.0, 400.0)).color(ui.c.muted))
        .child(icon_button(
            ui,
            "hit-back",
            ui.tr("Назад", "Previous"),
            &icons::ARROW_UP,
            |s, tx| {
                s.step_hit(-1, tx);
            },
        ))
        .child(icon_button(
            ui,
            "hit-next",
            ui.tr("Дальше", "Next"),
            &icons::ARROW_DOWN,
            |s, tx| {
                s.step_hit(1, tx);
            },
        ))
        .child(icon_button(
            ui,
            "hit-close",
            ui.tr("Закрыть", "Close"),
            &icons::CLOSE,
            |s, _| {
                s.meeting.search = None;
            },
        ));
    col()
        .key("search")
        .w_full()
        .sticky_top(12.0)
        .pb(GAP)
        .child(field)
}
