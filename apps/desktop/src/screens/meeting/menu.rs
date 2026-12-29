use rune::{El, HasPopup, Icon, col, el, icon, row, text};
use rune_headless::{Menu, MenuEntry, MenuItem, Placement};
use yc_app::api::MeetingDetail;

use crate::format;
use crate::state::State;
use crate::theme::{Ui, fonts, icons, quick};

const RENAME: &str = "rename";
const FIND: &str = "find";
const REBUILD: &str = "rebuild";
const AGAIN: &str = "again";
const NAMES: &str = "names";
const EXPORT: &str = "export";
const COPY: &str = "copy";
const FOLDER: &str = "folder";
const DELETE: &str = "delete";

pub fn build(s: &State, detail: &MeetingDetail, ui: Ui, layer: &mut Vec<El>) -> El {
    let trigger = el()
        .size(34.0, 34.0)
        .center()
        .radius(11.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.border)
        .hover_fill(ui.c.surface_2)
        .hover_motion(quick(), quick())
        .has_popup(HasPopup::Menu)
        .child(icon(&icons::DOTS, 16.0));
    let surface = col()
        .w(280.0)
        .padding(6.0)
        .radius(16.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.border)
        .shadow(14.0, 40.0, ui.c.shadow);
    let item = |id: &'static str, ru, en| MenuEntry::item(MenuItem::new(id, ui.tr(ru, en)));
    let mut entries = vec![
        item(RENAME, "Переименовать", "Rename"),
        item(FIND, "Найти в расшифровке", "Find in transcript"),
        item(REBUILD, "Пересобрать итоги", "Rebuild summary"),
    ];
    if detail.has_audio {
        entries.push(item(AGAIN, "Распознать заново", "Transcribe again"));
    }
    entries.extend([
        MenuEntry::Separator,
        item(NAMES, "Назвать спикеров", "Name speakers"),
        MenuEntry::Separator,
        item(EXPORT, "Экспорт", "Export"),
        item(COPY, "Скопировать для Claude", "Copy for Claude"),
    ]);
    if !detail.dir_path.is_empty() {
        entries.push(item(FOLDER, "Показать в папке", "Show in folder"));
    }
    entries.push(item(DELETE, "Удалить", "Delete"));

    let unnamed = s.meeting.unnamed();
    Menu::new("meeting-menu")
        .label(ui.tr("Действия со звонком", "Call actions"))
        .trigger(trigger.label(ui.tr("Ещё", "More")))
        .placement(Placement::BottomEnd)
        .open_state(&s.meeting.menu, |s: &mut State| &mut s.meeting.menu)
        .container(surface)
        .entries(entries)
        .render_separator(move || {
            el().w_full()
                .py(5.0)
                .px(4.0)
                .child(el().w_full().h(1.0).fill(ui.c.border))
        })
        .render_item(move |item| {
            let danger = item.id == DELETE;
            let color = if danger { ui.c.danger } else { ui.c.text };
            row()
                .w_full()
                .h(36.0)
                .px(11.0)
                .gap(11.0)
                .center_y()
                .radius(10.0)
                .focus_highlight(ui.c.surface_2)
                .child(icon(glyph(item.id), 15.0).color(if danger { color } else { ui.c.muted }))
                .child(text(item.label).font(fonts::SMALL).color(color).grow(1.0))
                .children(hint(item.id, unnamed, ui))
        })
        .on_choose_tx(|s: &mut State, _, id, tx| {
            s.meeting.menu.close();
            match id {
                RENAME => s.start_rename(tx),
                FIND => s.open_search(tx),
                REBUILD => s.rebuild_summary(),
                AGAIN => s.transcribe_again(),
                NAMES => s.open_naming(),
                EXPORT => s.export_meeting(),
                COPY => s.copy_for_claude(s.meeting.id.clone()),
                FOLDER => s.reveal_meeting(tx),
                DELETE => s.meeting.confirm_delete = true,
                _ => {}
            }
        })
        .build_anchored(layer)
}

fn glyph(id: &str) -> &'static Icon {
    match id {
        RENAME => &icons::TEXT,
        FIND => &icons::SEARCH,
        REBUILD => &icons::REFRESH,
        AGAIN => &icons::MIC,
        NAMES => &icons::PEOPLE,
        EXPORT => &icons::SHARE,
        COPY => &icons::COPY,
        FOLDER => &icons::EXTERNAL,
        _ => &icons::TRASH,
    }
}

fn hint(id: &str, unnamed: usize, ui: Ui) -> Option<El> {
    let quiet = |label: String| text(label).font(fonts::CAPTION).color(ui.c.muted);
    match id {
        FIND => Some(quiet(format::accelerator("CommandOrControl+F"))),
        EXPORT => Some(quiet("MD".to_owned())),
        NAMES if unnamed > 0 => {
            let new = format::new_voices(unnamed, ui.lang);
            Some(text(new).font(fonts::CAPTION).color(ui.c.accent_text))
        }
        _ => None,
    }
}
