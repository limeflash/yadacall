use rune::TextStyle;

pub const FILES: &[&[u8]] = &[
    include_bytes!("../../assets/fonts/Onest.ttf"),
    include_bytes!("../../assets/fonts/JetBrainsMono.ttf"),
];

pub const FAMILIES: (&str, &str) = ("Onest", "JetBrains Mono");

pub const fn sans(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).lh(size * 1.45)
}

pub const fn mono(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight)
        .mono()
        .lh(size * 1.45)
        .features("'tnum' 1, 'calt' 0")
}

pub const TITLE: TextStyle = TextStyle::new(26.0, 650.0).lh(31.2).tracking(-0.91);
pub const HEADING: TextStyle = TextStyle::new(24.0, 650.0).lh(28.8).tracking(-0.84);
pub const CARD_TITLE: TextStyle = sans(17.0, 650.0).tracking(-0.34);
pub const ITEM: TextStyle = sans(15.0, 600.0);
pub const BODY: TextStyle = sans(14.0, 400.0);
pub const BODY_STRONG: TextStyle = sans(14.0, 600.0);
pub const SMALL: TextStyle = sans(13.0, 400.0);
pub const SMALL_STRONG: TextStyle = sans(13.0, 600.0);
pub const CAPTION: TextStyle = sans(12.0, 400.0);
