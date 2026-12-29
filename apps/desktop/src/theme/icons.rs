use rune::Icon;

macro_rules! icons {
    ($($name:ident $width:literal $path:literal;)*) => {
        $(pub static $name: Icon = Icon {
            name: stringify!($name),
            view: 24.0,
            body: concat!(
                r#"<path fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width=""#,
                $width, r#"" d=""#, $path, r#""/>"#,
            ),
        };)*
    };
}

icons! {
    CHEVRON_RIGHT 2.2 "M9 5l7 7-7 7";
    CHEVRON_DOWN 2.2 "M6 9l6 6 6-6";
    BACK 2.2 "M15 5l-7 7 7 7";
    CLOSE 2.2 "M6 6l12 12M18 6L6 18";
    COPY 2.2 "M9 9h10v11H9zM5 15V4h10";
    LOCK 2.2 "M6 11h12v9H6zM8.5 11V8a3.5 3.5 0 0 1 7 0v3";
    MIC 2.2 "M12 3a3 3 0 0 0-3 3v6a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3zM5 11a7 7 0 0 0 14 0M12 18v3";
    MONITOR 2.2 "M3 5h18v11H3zM8 20h8M12 16v4";
    PAUSE 3 "M8 5v14M16 5v14";
    BOOKMARK 2.2 "M7 4h10v16l-5-4-5 4z";
    HEADPHONES 2.2 "M3 18v-6a9 9 0 0 1 18 0v6M21 19a2 2 0 0 1-2 2h-1a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2h3zM3 19a2 2 0 0 0 2 2h1a2 2 0 0 0 2-2v-3a2 2 0 0 0-2-2H3z";
    UPLOAD 2.2 "M12 16V4M12 4L8 8M12 4l4 4M4 20h16";
    ARROW_UP 2.2 "M12 19V5M6 11l6-6 6 6";
    PLUS 2.2 "M12 5v14M5 12h14";
    WARN 2.2 "M12 4l9 16H3L12 4zM12 10v4M12 17h.01";
    VIDEO 2.2 "M3 6h12v12H3zM15 10l6-3v10l-6-3";
    PHONE 2.2 "M5 4h4l2 5-2.5 1.5a11 11 0 0 0 5 5L15 13l5 2v4a2 2 0 0 1-2 2A16 16 0 0 1 3 6a2 2 0 0 1 2-2z";
    DOWNLOAD 2.2 "M12 4v11M7 10l5 5 5-5M5 20h14";
    SPINNER 3.2 "M12 3a9 9 0 1 0 9 9";
    CHECK 2.6 "M5 12.5l4.5 4.5L19 7.5";
    SEARCH 2.2 "M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM20 20l-4-4";
    REFRESH 2.2 "M20 12a8 8 0 1 1-2.4-5.7M20 4v5h-5";
    PEOPLE 2.2 "M15 20v-1.5a4 4 0 0 0-4-4H7a4 4 0 0 0-4 4V20M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7zM21 20v-1.5a4 4 0 0 0-3-3.9M15.5 4.2a3.5 3.5 0 0 1 0 6.6";
    SHARE 2.2 "M12 15V4M12 4L8 8M12 4l4 4M6 11H5v9h14v-9h-1";
    TRASH 2.2 "M5 7h14M10 7V4h4v3M7 7l1 13h8l1-13";
    LIST 2.2 "M9 6h11M9 12h11M9 18h11M4 6h.01M4 12h.01M4 18h.01";
    SUN 2.2 "M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM12 3v1.5M12 19.5V21M3 12h1.5M19.5 12H21M5.6 5.6l1.1 1.1M17.3 17.3l1.1 1.1M5.6 18.4l1.1-1.1M17.3 6.7l1.1-1.1";
    TEXT 2.2 "M4 6h16M4 10h16M4 14h10M4 18h7";
    EXTERNAL 2.2 "M14 4h6v6M20 4l-9 9M18 14v5H5V6h5";
    ARROW_DOWN 2.2 "M12 5v14M6 13l6 6 6-6";
    DOTS 3.8 "M5 12h.01M12 12h.01M19 12h.01";
    GEAR 1.9 "M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2zM15 12a3 3 0 1 1-6 0a3 3 0 0 1 6 0";
}

macro_rules! solid_icons {
    ($($name:ident $path:literal;)*) => {
        $(pub static $name: Icon = Icon {
            name: stringify!($name),
            view: 24.0,
            body: concat!(
                r#"<path fill="currentColor" stroke="currentColor" stroke-linejoin="round" stroke-width="2" d=""#,
                $path, r#""/>"#,
            ),
        };)*
    };
}

solid_icons! {
    MOON "M19.5 14.6A8 8 0 0 1 9.4 4.5a8 8 0 1 0 10.1 10.1z";
    PLAY "M7 4.5v15l12.5-7.5z";
    STOP "M8 5h8a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3H8a3 3 0 0 1-3-3V8a3 3 0 0 1 3-3z";
}
