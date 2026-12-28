use rune::{El, TextEdit, col, el, row, text, text_input};

use crate::components::avatar::avatar;
use crate::components::controls::field_box;
use crate::components::dialog::Sheet;
use crate::state::{Naming, State};
use crate::theme::{Ui, fonts, quick};

pub fn build(s: &State, ui: Ui, layer: &mut Vec<El>) {
    if s.meeting.confirm_delete {
        Sheet {
            key: "delete-meeting",
            title: ui.tr("Удалить звонок?", "Delete this call?"),
            message: ui.tr(
                "Запись, расшифровка и итоги удалятся с диска. Вернуть их не получится.",
                "The recording, transcript and summary will be removed from disk for good.",
            ),
            body: None,
            confirm: ui.tr("Удалить", "Delete"),
            danger: true,
        }
        .build(
            ui,
            |s| s.meeting.confirm_delete = false,
            |s, _| s.delete_meeting(),
            layer,
        );
    }
    if s.meeting.naming_open {
        let voices = s.meeting.naming.iter().enumerate();
        let list = col()
            .key("voices")
            .w_full()
            .max_h(380.0)
            .gap(12.0)
            .scroll(Default::default())
            .children(voices.map(|(i, naming)| voice(i, naming, ui)));
        Sheet {
            key: "name-speakers",
            title: ui.tr("Назвать спикеров", "Name speakers"),
            message: ui.tr(
                "Имена подставятся в расшифровку, итоги и задачи, а голос запомнится.",
                "Names go into the transcript, summary and tasks, and the voice is remembered.",
            ),
            body: Some(list),
            confirm: ui.tr("Сохранить", "Save"),
            danger: false,
        }
        .build(
            ui,
            |s| s.meeting.naming_open = false,
            |s, _| s.save_names(),
            layer,
        );
    }
}

fn voice(index: usize, naming: &Naming, ui: Ui) -> El {
    let typed = Some(naming.name.text.trim()).filter(|name| !name.is_empty());
    let field = field_box(ui, 42.0)
        .child(avatar(ui, &naming.key, typed, 24.0))
        .child(
            text_input(&naming.name, fonts::BODY)
                .key("name")
                .label(ui.tr("Имя спикера", "Speaker's name"))
                .single_line()
                .placeholder(ui.tr("Гость", "Guest"), ui.c.muted)
                .grow(1.0)
                .min_w(0.0)
                .on_edit_opt(move |s: &mut State| name_field(s, index))
                .on_submit(|s: &mut State, _| s.save_names()),
        );
    let suggestions = naming.suggestions.iter().map(|name| {
        let picked = typed == Some(name);
        let chosen = name.clone();
        el().key(format!("pick-{name}"))
            .role("button")
            .label(name.clone())
            .focusable(true)
            .h(24.0)
            .px(10.0)
            .center()
            .radius(12.0)
            .fill(if picked {
                ui.c.accent_soft
            } else {
                ui.c.surface_2
            })
            .hover_border(ui.c.accent_line)
            .hover_motion(quick(), quick())
            .on_press(move |s: &mut State| {
                if let Some(field) = name_field(s, index) {
                    *field = TextEdit::new(chosen.clone());
                }
            })
            .child(text(name.clone()).font(fonts::CAPTION))
    });
    col()
        .key(format!("voice-{}", naming.key))
        .w_full()
        .gap(7.0)
        .child(field)
        .children(
            (!naming.suggestions.is_empty())
                .then(|| row().w_full().flex_wrap().gap(6.0).children(suggestions)),
        )
}

fn name_field(s: &mut State, index: usize) -> Option<&mut TextEdit> {
    s.meeting
        .naming
        .get_mut(index)
        .map(|naming| &mut naming.name)
}
