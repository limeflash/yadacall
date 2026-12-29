use rune::Color;
use yc_app::api::{Settings, ThemeChoice};

pub const ACCENTS: [(&str, &str, &str); 6] = [
    ("#7dd3a0", "Мятный", "Mint"),
    ("#b8acf2", "Лаванда", "Lavender"),
    ("#8ec8ea", "Небесный", "Sky"),
    ("#dcc68c", "Песочный", "Sand"),
    ("#e6a6b0", "Роза", "Rose"),
    ("#b0cc90", "Шалфей", "Sage"),
];

const MINT: u32 = 0x7dd3a0;

#[derive(Clone, Copy, PartialEq)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color,
    pub surface: Color,
    pub surface_2: Color,
    pub border: Color,
    pub text: Color,
    pub muted: Color,
    pub faint: Color,
    pub them: Color,
    pub dock: Color,
    pub backdrop: Color,
    pub accent: Color,
    /// How far the accent's hue is from mint, in radians.
    pub accent_turn: f32,
    pub accent_soft: Color,
    pub accent_line: Color,
    pub accent_text: Color,
    pub on_accent: Color,
    /// Letters on a speaker's colour, whatever the theme.
    pub ink: Color,
    pub focus: Color,
    pub busy: Color,
    pub warning: Color,
    pub warning_soft: Color,
    pub warning_line: Color,
    pub warning_text: Color,
    pub danger: Color,
    pub danger_soft: Color,
    pub danger_line: Color,
    pub danger_text: Color,
    pub sand: Color,
    pub sand_soft: Color,
    /// Who speaks: the user, the first three voices, everyone else.
    pub speakers: [Color; 5],
    pub shadow: Color,
}

impl Palette {
    pub fn new(dark: bool, accent: Color) -> Self {
        let rgb = Color::srgb;
        let rgba = Color::srgba;
        if dark {
            let bg = rgb(0x0c0c0e);
            let border = rgb(0x25252b);
            Self {
                dark,
                bg,
                surface: rgb(0x141417),
                surface_2: rgb(0x1d1d22),
                border,
                text: rgb(0xf3f3f5),
                muted: rgb(0x8b8b94),
                faint: rgb(0x4a4a52),
                them: rgb(0xd4d4dc),
                dock: rgba(0x18181cc7),
                backdrop: rgba(0x00000080),
                accent,
                accent_turn: hue(accent) - hue(Color::srgb(MINT)),
                accent_soft: mix_oklch(accent, bg, 0.14),
                accent_line: mix_oklch(accent, border, 0.50),
                accent_text: accent,
                on_accent: bg,
                ink: bg,
                focus: accent,
                busy: rgb(0x8ec8ea),
                warning: rgb(0xfebc2e),
                warning_soft: rgba(0xfebc2e1f),
                warning_line: rgba(0xfebc2e59),
                warning_text: rgb(0xfebc2e),
                danger: rgb(0xff5a5f),
                danger_soft: rgba(0xff5a5f24),
                danger_line: rgb(0x853f3e),
                danger_text: rgb(0xff5a5f),
                sand: rgb(0xdcc68c),
                sand_soft: rgb(0x332f25),
                speakers: [0xb8acf2, 0x8ec8ea, 0xdcc68c, 0xe6a6b0, 0x8b8b94].map(rgb),
                shadow: rgba(0x00000080),
            }
        } else {
            let bg = rgb(0xf8f8f6);
            let border = rgb(0xe3e3df);
            let accent_text = mix_oklch(accent, Color::BLACK, 0.50);
            Self {
                dark,
                bg,
                surface: rgb(0xffffff),
                surface_2: rgb(0xefefec),
                border,
                text: rgb(0x16161a),
                muted: rgb(0x6b6b73),
                faint: rgb(0xc4c4c8),
                them: rgb(0xa4a4ac),
                dock: rgba(0xffffffd1),
                backdrop: rgba(0x00000080),
                accent,
                accent_turn: hue(accent) - hue(Color::srgb(MINT)),
                accent_soft: mix_oklch(accent, bg, 0.24),
                accent_line: mix_oklch(accent, border, 0.65),
                accent_text,
                on_accent: rgb(0x0c0c0e),
                ink: rgb(0x0c0c0e),
                focus: accent_text,
                busy: rgb(0x8ec8ea),
                warning: rgb(0xfebc2e),
                warning_soft: rgba(0xfebc2e1f),
                warning_line: rgba(0xfebc2e59),
                warning_text: rgb(0x63470b),
                danger: rgb(0xff5a5f),
                danger_soft: rgba(0xff5a5f24),
                danger_line: rgb(0xf9aaa6),
                danger_text: rgb(0x631e20),
                sand: rgb(0x5c4a12),
                sand_soft: rgb(0xf5efdf),
                speakers: [0xb8acf2, 0x8ec8ea, 0xdcc68c, 0xe6a6b0, 0x6b6b73].map(rgb),
                shadow: rgba(0x14141e40),
            }
        }
    }

    pub fn from_settings(settings: &Settings, system_dark: bool) -> Self {
        let dark = match settings.theme {
            ThemeChoice::System => system_dark,
            ThemeChoice::Light => false,
            ThemeChoice::Dark => true,
        };
        Self::new(dark, parse_accent(&settings.accent))
    }
}

pub fn parse_accent(value: &str) -> Color {
    rune::hex(value).unwrap_or_else(|| Color::srgb(MINT))
}

/// The HSL hue in radians.
fn hue(color: Color) -> f32 {
    let [r, g, b, _] = color.premul_srgb(1.0);
    let max = r.max(g).max(b);
    let spread = max - r.min(g).min(b);
    let sixth = if spread <= f32::EPSILON {
        0.0
    } else if max == r {
        (g - b) / spread
    } else if max == g {
        (b - r) / spread + 2.0
    } else {
        (r - g) / spread + 4.0
    };
    sixth * std::f32::consts::FRAC_PI_3
}

/// CSS `color-mix(in oklch, a share, b)`.
fn mix_oklch(a: Color, b: Color, share: f32) -> Color {
    let [al, aa, ab, _] = a.to_oklab();
    let [bl, ba, bb, _] = b.to_oklab();
    let (ac, bc) = (aa.hypot(ab), ba.hypot(bb));
    let hue = |a: f32, b: f32, chroma: f32| (chroma > 4e-6).then(|| b.atan2(a));
    let (ah, bh) = (hue(aa, ab, ac), hue(ba, bb, bc));
    let (ah, bh) = (ah.or(bh).unwrap_or(0.0), bh.or(ah).unwrap_or(0.0));
    let mut turn = ah - bh;
    if turn > std::f32::consts::PI {
        turn -= std::f32::consts::TAU;
    } else if turn < -std::f32::consts::PI {
        turn += std::f32::consts::TAU;
    }
    let lerp = |from: f32, to: f32| from + (to - from) * share;
    let (chroma, angle) = (lerp(bc, ac), bh + turn * share);
    Color::from_oklab_mapped([
        lerp(bl, al),
        chroma * angle.cos(),
        chroma * angle.sin(),
        1.0,
    ])
}
