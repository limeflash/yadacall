pub mod fonts;
pub mod icons;
pub mod palette;

use rune::{Anim, Curve, Easing, Transition};
use yc_app::api::{Settings, UiLanguage};

pub use palette::Palette;

pub const EASE_OUT_SOFT: Easing = Easing::cubic(0.2, 0.8, 0.2, 1.0);

/// What every view needs to paint itself: colours and the interface language.
#[derive(Clone, Copy, PartialEq)]
pub struct Ui {
    pub c: Palette,
    pub lang: UiLanguage,
}

impl Ui {
    pub fn new(settings: &Settings, system_dark: bool) -> Self {
        Self {
            c: Palette::from_settings(settings, system_dark),
            lang: settings.ui_language,
        }
    }

    pub fn tr(&self, ru: &'static str, en: &'static str) -> &'static str {
        match self.lang {
            UiLanguage::Ru => ru,
            UiLanguage::En => en,
        }
    }
}

pub fn quick() -> Anim {
    Anim::new(Curve::tween(0.16, Easing::EASE))
}

pub fn enter() -> (Transition, Anim, Anim) {
    (
        Transition::opacity().combined(Transition::offset(0.0, 10.0)),
        Anim::new(Curve::tween(0.45, EASE_OUT_SOFT)),
        Anim::new(Curve::tween(0.12, Easing::EASE_OUT)),
    )
}

pub fn settle() -> Anim {
    Anim::new(Curve::tween(0.34, EASE_OUT_SOFT))
}
