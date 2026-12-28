use chrono::{Local, NaiveTime, TimeZone, Utc};

use crate::dictation::Entry;

const TEXTS: [(u32, u32, &str, Option<&str>); 5] = [
    (
        14,
        52,
        "Аня, привет! Макеты экрана разрешений обновил, ссылка в задаче. Посмотри второй вариант — там запрос микрофона уже после звонка.",
        Some("Telegram"),
    ),
    (
        13,
        20,
        "Проверить контраст вторичного текста в светлой теме, сейчас на грани.",
        Some("Заметки"),
    ),
    (
        12,
        7,
        "Сделай компонент карточки компактнее: отступ 12, радиус 14, и убери тень.",
        Some("Claude"),
    ),
    (
        12,
        1,
        "Борис, билд с новым порядком экранов посмотрел, всё ок, можно в тест",
        Some("Slack"),
    ),
    (11, 55, "Забрать сертификат из копицентра.", None),
];

/// What was dictated today.
pub fn dictations() -> Vec<Entry> {
    let today = Local::now().date_naive();
    TEXTS
        .iter()
        .filter_map(|&(hour, minute, text, app)| {
            let at = today.and_time(NaiveTime::from_hms_opt(hour, minute, 0)?);
            Some(Entry {
                id: format!("dictation-{hour}-{minute}"),
                text: text.into(),
                app: app.map(str::to_owned),
                at: Local
                    .from_local_datetime(&at)
                    .earliest()?
                    .with_timezone(&Utc),
            })
        })
        .collect()
}
