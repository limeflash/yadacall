//! Errors and failed statuses in words for the user.

use yc_core::meeting::MeetingStatus;

/// A short, actionable message for `e`, in Russian (the UI maps it to the interface language).
pub fn friendly(e: &yc_core::Error) -> &'static str {
    use yc_core::Error as E;
    use yc_core::error::PermissionKind;
    match e {
        E::Permission(PermissionKind::Microphone) => {
            "Нет доступа к микрофону. Разреши его в настройках системы."
        }
        E::Permission(PermissionKind::SystemAudio) => {
            "Нет доступа к системному звуку. Разреши его в настройках системы."
        }
        E::Permission(PermissionKind::ScreenRecording) => {
            "Чтобы сохранять снимки, разреши запись экрана"
        }
        E::Device(_) => "Проблема с аудиоустройством. Проверь, что оно подключено, и повтори.",
        E::ModelMissing(_) => "Нужная модель не установлена. Скачай её в разделе «Модели».",
        E::Model { .. } => "Модель не смогла выполнить задачу. Попробуй ещё раз или выбери другую.",
        E::DiskFull { .. } => "Не хватает места на диске. Освободи его и повтори.",
        E::Network(_) => "Нет связи с сервером. Проверь интернет и повтори.",
        E::Integrity(_) => "Файл повреждён. Скачай его заново.",
        E::Storage(_) => "Не удалось прочитать или сохранить данные приложения.",
        E::Llm(_) => "Языковая модель не ответила. Проверь настройки итогов и повтори.",
        E::Cancelled => "Отменено.",
        E::NotFound(_) => "Не найдено: возможно, это уже удалено.",
        E::Invalid(m) if m.contains("GOOGLE_OAUTH.md") => {
            "Вход через Google не настроен в этой сборке."
        }
        E::Invalid(m) if m.contains("active recording") => {
            "Идёт запись. Заверши или отмени её, потом обнови приложение."
        }
        E::Invalid(m) if m.contains("sign in again") => "Вход в Google истёк. Войди заново.",
        E::Invalid(m) if m.contains("sign-in was denied") => "Вход в Google отменён.",
        E::Invalid(m) if m.contains("summaries are turned off") => "Итоги выключены в настройках.",
        E::Invalid(_) => "Сейчас это действие недоступно.",
        E::Io(_) => "Ошибка чтения или записи файла.",
    }
}

/// Same idea for an error that only survived as text (`Error::to_string()` of the engine's own errors).
fn friendly_known(text: &str) -> Option<&'static str> {
    Some(if text.starts_with("llm provider error") {
        "Языковая модель не ответила. Проверь настройки итогов и повтори."
    } else if text.starts_with("network error") {
        "Нет связи с сервером. Проверь интернет и повтори."
    } else if text.contains("is not installed") {
        "Нужная модель не установлена. Скачай её в разделе «Модели»."
    } else if text.starts_with("not enough disk space") {
        "Не хватает места на диске. Освободи его и повтори."
    } else if text.starts_with("audio device error") {
        "Проблема с аудиоустройством. Проверь, что оно подключено, и повтори."
    } else if text.starts_with("model `") {
        "Модель не смогла выполнить задачу. Попробуй ещё раз или выбери другую."
    } else if text.starts_with("storage error") || text.starts_with("integrity check") {
        "Не удалось прочитать или сохранить данные приложения."
    } else {
        return None;
    })
}

/// Message for a failed answer.
pub fn friendly_text(text: &str) -> &'static str {
    friendly_known(text).unwrap_or("Не удалось получить ответ. Попробуй ещё раз.")
}

/// Replaces the raw engine text of a failed meeting by a short message (the UI translates it).
pub fn friendly_status(status: MeetingStatus) -> MeetingStatus {
    match status {
        MeetingStatus::Failed {
            stage,
            message,
            retryable,
        } => MeetingStatus::Failed {
            stage,
            message: friendly_known(&message)
                .unwrap_or("Не удалось обработать запись. Попробуй повторить обработку.")
                .to_owned(),
            retryable,
        },
        other => other,
    }
}
