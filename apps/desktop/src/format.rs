use std::time::Duration;

use chrono::{DateTime, Datelike, Local, NaiveDate, Utc};
use yc_app::api::UiLanguage;

const MONTHS_RU: [&str; 12] = [
    "января",
    "февраля",
    "марта",
    "апреля",
    "мая",
    "июня",
    "июля",
    "августа",
    "сентября",
    "октября",
    "ноября",
    "декабря",
];
const MONTHS_RU_SHORT: [&str; 12] = [
    "янв", "фев", "мар", "апр", "мая", "июн", "июл", "авг", "сен", "окт", "ноя", "дек",
];
const WEEKDAYS_RU: [&str; 7] = [
    "Понедельник",
    "Вторник",
    "Среда",
    "Четверг",
    "Пятница",
    "Суббота",
    "Воскресенье",
];

pub fn day_of(at: DateTime<Utc>) -> NaiveDate {
    at.with_timezone(&Local).date_naive()
}

/// "14:05".
pub fn time(at: DateTime<Utc>) -> String {
    at.with_timezone(&Local).format("%H:%M").to_string()
}

/// "12:48", "1:02:05".
pub fn clock(elapsed: Duration) -> String {
    let seconds = elapsed.as_secs();
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

/// "47 мин", "1 ч 12 мин".
pub fn duration(ms: u64, lang: UiLanguage) -> String {
    minutes(((ms + 30_000) / 60_000).max(1), lang)
}

fn minutes(total: u64, lang: UiLanguage) -> String {
    let (h, m) = (total / 60, total % 60);
    let (hour, minute) = match lang {
        UiLanguage::Ru => ("ч", "мин"),
        UiLanguage::En => ("h", "min"),
    };
    match (h, m) {
        (0, m) => format!("{m} {minute}"),
        (h, 0) => format!("{h} {hour}"),
        (h, m) => format!("{h} {hour} {m} {minute}"),
    }
}

/// "через 1 ч 47 мин", "идёт 12 мин".
pub fn until(start: DateTime<Utc>, now: DateTime<Utc>, lang: UiLanguage) -> String {
    let left = (start - now).num_seconds();
    let total = (left.unsigned_abs() + 30) / 60;
    match (lang, left > 0, total) {
        (UiLanguage::Ru, _, 0) => "сейчас".to_owned(),
        (UiLanguage::En, _, 0) => "now".to_owned(),
        (UiLanguage::Ru, true, m) => format!("через {}", minutes(m, lang)),
        (UiLanguage::Ru, false, m) => format!("идёт {}", minutes(m, lang)),
        (UiLanguage::En, true, m) => format!("in {}", minutes(m, lang)),
        (UiLanguage::En, false, m) => format!("started {} ago", minutes(m, lang)),
    }
}

/// "1:52" when it is close, "17 мин" otherwise, "идёт 2:05" once it has begun.
pub fn left(start: DateTime<Utc>, now: DateTime<Utc>, lang: UiLanguage) -> String {
    let seconds = (start - now).num_seconds();
    if seconds <= 0 {
        return countdown(start, now, lang);
    }
    if seconds < crate::state::CLOSE.num_seconds() {
        return format!("{}:{:02}", seconds / 60, seconds % 60);
    }
    minutes((seconds as u64 + 30) / 60, lang)
}

/// "Через 2 минуты".
pub fn in_minutes(count: u8, lang: UiLanguage) -> String {
    let n = usize::from(count);
    match lang {
        UiLanguage::Ru => format!("Через {n} {}", plural(n, ["минуту", "минуты", "минут"])),
        UiLanguage::En if n == 1 => "In a minute".to_owned(),
        UiLanguage::En => format!("In {n} minutes"),
    }
}

/// "4 задачи, 1 на тебе".
pub fn tasks(count: usize, mine: usize, lang: UiLanguage) -> Option<String> {
    let all = match (count, lang) {
        (0, _) => return None,
        (n, UiLanguage::Ru) => format!("{n} {}", plural(n, ["задача", "задачи", "задач"])),
        (1, UiLanguage::En) => "1 task".to_owned(),
        (n, UiLanguage::En) => format!("{n} tasks"),
    };
    Some(match (mine, lang) {
        (0, _) => all,
        (n, UiLanguage::Ru) => format!("{all}, {n} на тебе"),
        (n, UiLanguage::En) => format!("{all}, {n} on you"),
    })
}

/// "через 4:05" when the start is close, "через 1 ч 47 мин" otherwise, "идёт 2:05" after it.
pub fn countdown(start: DateTime<Utc>, now: DateTime<Utc>, lang: UiLanguage) -> String {
    let left = (start - now).num_seconds();
    if left >= crate::state::CLOSE.num_seconds() {
        return until(start, now, lang);
    }
    let shown = left.unsigned_abs();
    let shown = if shown < 3600 {
        format!("{}:{:02}", shown / 60, shown % 60)
    } else {
        minutes(shown / 60, lang)
    };
    match (lang, left > 0) {
        (UiLanguage::Ru, true) => format!("через {shown}"),
        (UiLanguage::Ru, false) => format!("идёт {shown}"),
        (UiLanguage::En, true) => format!("in {shown}"),
        (UiLanguage::En, false) => format!("on for {shown}"),
    }
}

/// "понедельник, 12 октября".
pub fn weekday_and_day(day: NaiveDate, lang: UiLanguage) -> String {
    match lang {
        UiLanguage::Ru => {
            let weekday = WEEKDAYS_RU[day.weekday().num_days_from_monday() as usize];
            format!(
                "{}, {} {}",
                weekday.to_lowercase(),
                day.day(),
                MONTHS_RU[day.month0() as usize]
            )
        }
        UiLanguage::En => day.format("%A, %B %-d").to_string(),
    }
}

/// "3 встречи".
pub fn calls(count: usize, lang: UiLanguage) -> String {
    match lang {
        UiLanguage::Ru => {
            format!(
                "{count} {}",
                plural(count, ["встреча", "встречи", "встреч"])
            )
        }
        UiLanguage::En if count == 1 => "1 call".to_owned(),
        UiLanguage::En => format!("{count} calls"),
    }
}

/// "Сегодня", "Вчера", "Пятница, 9 октября".
pub fn day_heading(day: NaiveDate, today: NaiveDate, lang: UiLanguage) -> String {
    let age = (today - day).num_days();
    match (lang, age) {
        (UiLanguage::Ru, 0) => "Сегодня".to_owned(),
        (UiLanguage::Ru, 1) => "Вчера".to_owned(),
        (UiLanguage::En, 0) => "Today".to_owned(),
        (UiLanguage::En, 1) => "Yesterday".to_owned(),
        (UiLanguage::Ru, _) => {
            let weekday = WEEKDAYS_RU[day.weekday().num_days_from_monday() as usize];
            let month = MONTHS_RU[day.month0() as usize];
            if day.year() == today.year() {
                format!("{weekday}, {} {month}", day.day())
            } else {
                format!("{} {month} {}", day.day(), day.year())
            }
        }
        (UiLanguage::En, _) if day.year() == today.year() => day.format("%A, %B %-d").to_string(),
        (UiLanguage::En, _) => day.format("%B %-d, %Y").to_string(),
    }
}

/// "до 15 окт" for a date, the model's own words otherwise.
pub fn due(due: Option<&str>, lang: UiLanguage) -> String {
    let Some(due) = due else {
        return match lang {
            UiLanguage::Ru => "без срока".to_owned(),
            UiLanguage::En => "no date".to_owned(),
        };
    };
    match (NaiveDate::parse_from_str(due, "%Y-%m-%d"), lang) {
        (Ok(day), UiLanguage::Ru) => {
            format!(
                "до {} {}",
                day.day(),
                MONTHS_RU_SHORT[day.month0() as usize]
            )
        }
        (Ok(day), UiLanguage::En) => day.format("by %b %-d").to_string(),
        (Err(_), _) => due.to_owned(),
    }
}

/// "Alt+Shift+R" the way this system writes shortcuts: "⌥⇧R" on a Mac.
pub fn accelerator(keys: &str) -> String {
    if !cfg!(target_os = "macos") {
        return keys.to_owned();
    }
    keys.split('+')
        .map(|key| match key.to_ascii_lowercase().as_str() {
            "alt" | "option" => "⌥",
            "shift" => "⇧",
            "cmd" | "command" | "super" | "commandorcontrol" => "⌘",
            "ctrl" | "control" => "⌃",
            _ => key,
        })
        .collect()
}

/// "12 окт".
pub fn short_day(day: NaiveDate, lang: UiLanguage) -> String {
    match lang {
        UiLanguage::Ru => format!("{} {}", day.day(), MONTHS_RU_SHORT[day.month0() as usize]),
        UiLanguage::En => day.format("%b %-d").to_string(),
    }
}

/// "15 окт" for a date, the model's own words otherwise.
pub fn due_day(due: &str, lang: UiLanguage) -> String {
    NaiveDate::parse_from_str(due, "%Y-%m-%d")
        .map_or_else(|_| due.to_owned(), |day| short_day(day, lang))
}

/// "1 новый", "2 новых".
pub fn new_voices(count: usize, lang: UiLanguage) -> String {
    match lang {
        UiLanguage::Ru => format!("{count} {}", plural(count, ["новый", "новых", "новых"])),
        UiLanguage::En => format!("{count} new"),
    }
}

/// " и 2 гостя".
pub fn and_guests(count: usize, lang: UiLanguage) -> String {
    match lang {
        UiLanguage::Ru => format!(" и {count} {}", plural(count, ["гость", "гостя", "гостей"])),
        UiLanguage::En => format!(" and {count} guests"),
    }
}

/// Picks the Russian form for a count: "1 звонок", "2 звонка", "5 звонков".
pub fn plural(count: usize, [one, few, many]: [&'static str; 3]) -> &'static str {
    match (count % 10, count % 100) {
        (1, rest) if rest != 11 => one,
        (2..=4, rest) if !(12..=14).contains(&rest) => few,
        _ => many,
    }
}

/// "12 встреч на неделе".
pub fn calls_a_week(count: usize, lang: UiLanguage) -> String {
    let calls = calls(count, lang);
    match lang {
        UiLanguage::Ru => format!("{calls} на неделе"),
        UiLanguage::En => format!("{calls} this week"),
    }
}

/// "230 МБ", "1,6 ГБ", "8,9 МБ" under ten.
pub fn bytes(count: u64, lang: UiLanguage) -> String {
    let (mb, gb) = match lang {
        UiLanguage::Ru => ("МБ", "ГБ"),
        UiLanguage::En => ("MB", "GB"),
    };
    let megabytes = count as f64 / 1e6;
    if megabytes >= 999.5 {
        format!("{} {gb}", decimal(megabytes / 1e3, lang))
    } else if megabytes >= 9.95 {
        format!("{megabytes:.0} {mb}")
    } else {
        format!("{} {mb}", decimal(megabytes, lang))
    }
}

fn decimal(value: f64, lang: UiLanguage) -> String {
    let shown = format!("{value:.1}");
    match lang {
        UiLanguage::Ru => shown.replace('.', ","),
        UiLanguage::En => shown,
    }
}

/// "1,4 с".
pub fn seconds(ms: u64, lang: UiLanguage) -> String {
    let unit = match lang {
        UiLanguage::Ru => "с",
        UiLanguage::En => "s",
    };
    format!("{} {unit}", decimal(ms as f64 / 1e3, lang))
}

/// "~9 с", "~4 мин".
pub fn remaining(seconds: u64, lang: UiLanguage) -> String {
    if seconds > 60 {
        format!("~{}", minutes(seconds.div_ceil(60), lang))
    } else {
        let unit = match lang {
            UiLanguage::Ru => "с",
            UiLanguage::En => "s",
        };
        format!("~{} {unit}", seconds.max(1))
    }
}

/// A model's name without how it was packed: "GigaAM v3 RNNT", not "GigaAM v3 RNNT int8".
pub fn model_name(name: &str) -> &str {
    let packing = |word: &str| {
        let word = word.to_ascii_lowercase();
        word.starts_with("int8") || word.starts_with("q4") || word == "gguf"
    };
    let end = name.split_whitespace().find(|word| packing(word));
    end.map_or(name, |word| {
        name[..word.as_ptr() as usize - name.as_ptr() as usize].trim_end()
    })
}

const LANGUAGES: &[(&str, &str, &str)] = &[
    ("ru", "Русский", "Russian"),
    ("en", "Английский", "English"),
    ("uk", "Украинский", "Ukrainian"),
    ("tr", "Турецкий", "Turkish"),
    ("es", "Испанский", "Spanish"),
    ("de", "Немецкий", "German"),
    ("fr", "Французский", "French"),
    ("pl", "Польский", "Polish"),
    ("zh", "Китайский", "Chinese"),
    ("it", "Итальянский", "Italian"),
    ("pt", "Португальский", "Portuguese"),
    ("kk", "Казахский", "Kazakh"),
    ("be", "Белорусский", "Belarusian"),
    ("uz", "Узбекский", "Uzbek"),
    ("ka", "Грузинский", "Georgian"),
    ("hy", "Армянский", "Armenian"),
    ("az", "Азербайджанский", "Azerbaijani"),
    ("ky", "Киргизский", "Kyrgyz"),
    ("tg", "Таджикский", "Tajik"),
    ("tk", "Туркменский", "Turkmen"),
    ("tt", "Татарский", "Tatar"),
    ("ba", "Башкирский", "Bashkir"),
    ("cs", "Чешский", "Czech"),
    ("sk", "Словацкий", "Slovak"),
    ("nl", "Нидерландский", "Dutch"),
    ("sv", "Шведский", "Swedish"),
    ("no", "Норвежский", "Norwegian"),
    ("da", "Датский", "Danish"),
    ("is", "Исландский", "Icelandic"),
    ("fi", "Финский", "Finnish"),
    ("et", "Эстонский", "Estonian"),
    ("lt", "Литовский", "Lithuanian"),
    ("lv", "Латышский", "Latvian"),
    ("hu", "Венгерский", "Hungarian"),
    ("ro", "Румынский", "Romanian"),
    ("sq", "Албанский", "Albanian"),
    ("bg", "Болгарский", "Bulgarian"),
    ("sr", "Сербский", "Serbian"),
    ("hr", "Хорватский", "Croatian"),
    ("bs", "Боснийский", "Bosnian"),
    ("sl", "Словенский", "Slovenian"),
    ("mk", "Македонский", "Macedonian"),
    ("el", "Греческий", "Greek"),
    ("ja", "Японский", "Japanese"),
    ("ko", "Корейский", "Korean"),
    ("yue", "Кантонский", "Cantonese"),
    ("vi", "Вьетнамский", "Vietnamese"),
    ("th", "Тайский", "Thai"),
    ("lo", "Лаосский", "Lao"),
    ("km", "Кхмерский", "Khmer"),
    ("my", "Бирманский", "Burmese"),
    ("id", "Индонезийский", "Indonesian"),
    ("ms", "Малайский", "Malay"),
    ("mn", "Монгольский", "Mongolian"),
    ("ar", "Арабский", "Arabic"),
    ("he", "Иврит", "Hebrew"),
    ("fa", "Персидский", "Persian"),
    ("ku", "Курдский", "Kurdish"),
    ("hi", "Хинди", "Hindi"),
    ("mr", "Маратхи", "Marathi"),
    ("ur", "Урду", "Urdu"),
    ("bn", "Бенгальский", "Bengali"),
    ("gu", "Гуджарати", "Gujarati"),
    ("pa", "Панджаби", "Punjabi"),
    ("si", "Сингальский", "Sinhala"),
    ("or", "Ория", "Odia"),
    ("as", "Ассамский", "Assamese"),
    ("ta", "Тамильский", "Tamil"),
    ("te", "Телугу", "Telugu"),
    ("kn", "Каннада", "Kannada"),
    ("ml", "Малаялам", "Malayalam"),
    ("am", "Амхарский", "Amharic"),
    ("af", "Африкаанс", "Afrikaans"),
];

/// A language's place in lists and its name.
pub fn language(code: &str, lang: UiLanguage) -> Option<(usize, &'static str)> {
    let place = LANGUAGES.iter().position(|(known, ..)| *known == code)?;
    let (_, ru, en) = LANGUAGES[place];
    Some(match lang {
        UiLanguage::Ru => (place, ru),
        UiLanguage::En => (place, en),
    })
}

/// The caps of a shortcut: "⌥", "⇧", "R" on a Mac, "Alt", "Shift", "R" elsewhere.
pub fn keycaps(shortcut: &str) -> Vec<String> {
    let mac = cfg!(target_os = "macos");
    let cap = |key: &str| {
        let name = key.trim().to_ascii_lowercase();
        let (side, base) = if let Some(base) = name.strip_prefix("left_") {
            ("L", base)
        } else if let Some(base) = name.strip_prefix("right_") {
            ("R", base)
        } else {
            ("", name.as_str())
        };
        let shown = match (base, mac) {
            ("alt" | "option", true) => "⌥",
            ("shift", true) => "⇧",
            ("super" | "cmd" | "command", true) => "⌘",
            ("ctrl" | "control", true) => "⌃",
            ("alt", false) => "Alt",
            ("shift", false) => "Shift",
            ("super", false) => "Win",
            ("ctrl" | "control", false) => "Ctrl",
            ("space", _) => return "Space".to_owned(),
            (other, _) if other.chars().count() == 1 => return other.to_uppercase(),
            (other, _) => {
                let mut letters = other.chars();
                let first = letters.next().map(|c| c.to_uppercase().to_string());
                return first.unwrap_or_default() + letters.as_str();
            }
        };
        match side {
            "R" => format!("{shown} →"),
            "L" => format!("← {shown}"),
            _ => shown.to_owned(),
        }
    };
    shortcut.split('+').map(cap).collect()
}
