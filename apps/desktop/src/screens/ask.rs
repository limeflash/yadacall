use rune::{El, InlineAlign, InlineBox, Transition, col, el, icon, row, spacer, text};
use yc_app::api::{Citation, MemoryAction, MemoryChange, UiLanguage};

use crate::components::controls::{Dock, ask_dock, back_link, chip_button};
use crate::components::form::{Tone, caption, pill};
use crate::format;
use crate::screens::Route;
use crate::state::{About, Ask, Progress, State};
use crate::theme::{Ui, enter, fonts, icons, quick};

const COLUMN: f32 = 640.0;

pub fn view(s: &State, ui: Ui) -> El {
    let ask = &s.ask;
    let (transition, enter, exit) = enter();
    let question = row().w_full().pl(64.0).child(spacer()).child(
        text(ask.asked.clone())
            .font(fonts::sans(15.0, 400.0).lh(22.5))
            .wrap()
            .shrink()
            .px(14.0)
            .py(10.0)
            .corners([18.0, 18.0, 6.0, 18.0])
            .fill(ui.c.accent_soft),
    );
    el().w_full()
        .child(
            col()
                .key("ask-scroll")
                .w_full()
                .h_full()
                .scroll(Default::default())
                .child(
                    col()
                        .key("ask-column")
                        .w_full()
                        .max_w(COLUMN)
                        .self_center()
                        .px(28.0)
                        .pt(8.0)
                        .pb(130.0)
                        .gap(20.0)
                        .transition(transition)
                        .transition_motion(enter, exit)
                        .child(back(ask.about.clone(), ui))
                        .child(question)
                        .child(answer(ask, ui)),
                ),
        )
        .child(ask_dock(
            s,
            ui,
            Dock {
                width: 584.0,
                side: 28.0,
                placeholder: ui.tr("Спроси ещё", "Ask something else"),
                above: None,
            },
        ))
}

fn back(about: Option<About>, ui: Ui) -> El {
    match about {
        Some(about) => back_link(ui, about.title, move |s| s.open_meeting(&about.id, None)),
        None => back_link(ui, ui.tr("Звонки", "Calls"), |s| s.go(Route::Calls)),
    }
}

fn answer(ask: &Ask, ui: Ui) -> El {
    let nothing = ask.answer.trim().is_empty();
    let body = match &ask.progress {
        Progress::Failed(message) => text(message.clone())
            .font(fonts::BODY)
            .color(ui.c.danger_text)
            .wrap(),
        Progress::Done { .. } if nothing && ask.citations.is_empty() => text(ui.tr(
            "В звонках ничего похожего не нашлось",
            "Nothing like that in your calls",
        ))
        .font(fonts::BODY)
        .color(ui.c.muted),
        Progress::Done {
            generated: false, ..
        } => text(ui.tr("Вот где об этом говорили", "Here is where it came up"))
            .font(fonts::BODY)
            .color(ui.c.muted),
        _ if nothing => text(ui.tr("Ищу в звонках…", "Looking through your calls…"))
            .font(fonts::BODY)
            .color(ui.c.muted),
        _ => prose(ask, ui),
    };
    col()
        .key("answer")
        .role("article")
        .w_full()
        .gap(14.0)
        .child(body)
        .children((!ask.citations.is_empty()).then(|| sources(ask, ui)))
        .children(match &ask.progress {
            Progress::Done {
                provider, notes, ..
            } if !nothing => Some(footer(ask, provider.as_deref(), *notes, ui)),
            _ => None,
        })
        .children((!ask.remembered.is_empty()).then(|| remembered(&ask.remembered, ui)))
}

/// The answer with its `[1]` marks turned into buttons.
fn prose(ask: &Ask, ui: Ui) -> El {
    let (plain, marks) = split_marks(&ask.answer);
    let mut body = text(plain)
        .key("prose")
        .font(fonts::sans(15.0, 400.0).lh(25.5))
        .wrap()
        .w_full()
        .selectable(true);
    let done = matches!(ask.progress, Progress::Done { .. });
    for (at, number) in marks {
        let known = ask.citations.iter().any(|c| c.n == number);
        if done && !known {
            continue;
        }
        let slot = InlineBox::new(22.0, 18.0).align(InlineAlign::Middle);
        let mark = el().size(22.0, 18.0).px(1.0).child(
            el().key(format!("mark-{at}"))
                .role("button")
                .label(format!("{} {number}", ui.tr("Источник", "Source")))
                .focusable(known)
                .size(20.0, 18.0)
                .center()
                .radius(6.0)
                .fill(ui.c.surface_2)
                .border(1.0, ui.c.border)
                .hover_border(ui.c.accent_line)
                .on_press(move |s: &mut State| {
                    s.ask.picked = (s.ask.picked != Some(number)).then_some(number);
                })
                .child(
                    text(number.to_string())
                        .font(fonts::mono(10.0, 600.0))
                        .color(ui.c.accent_text),
                ),
        );
        body = body.inline(at, slot, mark);
    }
    body
}

/// Cuts `[n]` marks out of the text and says where each one stood.
fn split_marks(answer: &str) -> (String, Vec<(usize, u32)>) {
    let mut plain = String::with_capacity(answer.len());
    let mut marks = Vec::new();
    let mut rest = answer.trim();
    while let Some(open) = rest.find('[') {
        let (before, tail) = rest.split_at(open);
        plain.push_str(before);
        let number = tail[1..]
            .split_once(']')
            .and_then(|(digits, after)| Some((digits.trim().parse().ok()?, after)));
        match number {
            Some((number, after)) => {
                marks.push((plain.len(), number));
                rest = after;
            }
            None => {
                plain.push('[');
                rest = &tail[1..];
            }
        }
    }
    plain.push_str(rest);
    (plain, marks)
}

fn sources(ask: &Ask, ui: Ui) -> El {
    let mut list = col()
        .key("sources")
        .role("list")
        .label(ui.tr("Источники", "Sources"))
        .w_full()
        .radius(16.0)
        .clip_rounded(16.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.border)
        .transition(Transition::opacity());
    for (i, citation) in ask.citations.iter().enumerate() {
        if i > 0 {
            list = list.child(el().w_full().h(1.0).fill(ui.c.border));
        }
        list = list.child(source(citation, ask.picked == Some(citation.n), ui));
    }
    list
}

fn source(citation: &Citation, picked: bool, ui: Ui) -> El {
    let day = format::short_day(format::day_of(citation.started_at), ui.lang);
    let at = std::time::Duration::from_millis(citation.at_ms);
    let (id, at_ms) = (citation.meeting_id.clone(), citation.at_ms);
    row()
        .key(format!("source-{}", citation.n))
        .role("button")
        .label(citation.meeting_title.clone())
        .focusable(true)
        .w_full()
        .gap(12.0)
        .items_baseline()
        .px(15.0)
        .py(12.0)
        .fill(if picked {
            ui.c.accent_soft
        } else {
            ui.c.surface
        })
        .hover_fill(ui.c.surface_2)
        .hover_motion(quick(), quick())
        .on_press(move |s: &mut State| s.open_meeting(&id, Some(at_ms)))
        .child(
            text(citation.n.to_string())
                .font(fonts::mono(11.0, 600.0))
                .color(ui.c.muted),
        )
        .child(
            col()
                .grow(1.0)
                .flex_basis(0.0)
                .min_w(0.0)
                .gap(2.0)
                .child(
                    row()
                        .w_full()
                        .gap(6.0)
                        .items_baseline()
                        .child(
                            text(citation.meeting_title.clone())
                                .font(fonts::SMALL_STRONG)
                                .shrink()
                                .truncate(),
                        )
                        .child(
                            text(format!("· {day}"))
                                .font(fonts::mono(13.0, 500.0))
                                .color(ui.c.muted),
                        ),
                )
                .child(
                    text(format!("{}: «{}»", citation.speaker, citation.quote))
                        .font(fonts::SMALL)
                        .color(ui.c.muted)
                        .truncate(),
                ),
        )
        .child(
            text(format!("▸ {}", format::clock(at)))
                .font(fonts::mono(11.0, 400.0))
                .color(ui.c.accent_text),
        )
}

/// What the question left in the memory, with a way to take it back.
fn remembered(changes: &[MemoryChange], ui: Ui) -> El {
    let line = |change: &MemoryChange| {
        let what = match change.action {
            MemoryAction::Added => ui.tr("Запомнил", "Remembered"),
            MemoryAction::Replaced => ui.tr("Поправил заметку", "Changed a note"),
            MemoryAction::Removed => ui.tr("Забыл", "Forgot"),
        };
        let words = text(change.text.clone()).font(fonts::SMALL).wrap();
        col()
            .w_full()
            .gap(1.0)
            .child(text(what).font(fonts::CAPTION).color(ui.c.muted))
            .child(words)
    };
    let lines = col().w_full().gap(8.0).children(changes.iter().map(line));
    row()
        .key("remembered")
        .role("status")
        .w_full()
        .gap(12.0)
        .center_y()
        .px(15.0)
        .py(10.0)
        .radius(16.0)
        .border(1.0, ui.c.border)
        .transition(Transition::opacity())
        .child(caption(ui, lines, None))
        .child(pill(
            ui,
            "undo-remembered",
            Tone::Plain,
            None,
            ui.tr("Отменить", "Undo"),
            |s, _| s.undo_remembered(),
        ))
}

fn footer(ask: &Ask, provider: Option<&str>, notes: bool, ui: Ui) -> El {
    let origin = match (provider, ui.lang) {
        (None, UiLanguage::Ru) => "Посчитано на этом компьютере".to_owned(),
        (None, UiLanguage::En) => "Worked out on this computer".to_owned(),
        (Some(name), UiLanguage::Ru) if notes => {
            format!("Отрывки и заметки о тебе отправлены в {name}, звук нет")
        }
        (Some(name), UiLanguage::En) if notes => {
            format!("Excerpts and notes about you went to {name}, no audio")
        }
        (Some(name), UiLanguage::Ru) => format!("Отрывки текста отправлены в {name}, звук нет"),
        (Some(name), UiLanguage::En) => format!("Text excerpts went to {name}, no audio"),
    };
    let (plain, _) = split_marks(&ask.answer);
    row()
        .key("footer")
        .w_full()
        .gap(12.0)
        .center_y()
        .transition(Transition::opacity())
        .child(chip_button(
            ui,
            "copy",
            &icons::COPY,
            ui.tr("Копировать", "Copy"),
            move |s, tx| {
                tx.copy(plain.clone());
                s.say(s.tr("Ответ в буфере", "Answer copied"));
            },
        ))
        .child(spacer())
        .children(
            provider
                .is_none()
                .then(|| icon(&icons::LOCK, 12.0).color(ui.c.muted)),
        )
        .child(
            text(origin)
                .font(fonts::CAPTION)
                .color(ui.c.muted)
                .shrink()
                .truncate(),
        )
}
