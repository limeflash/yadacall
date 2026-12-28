use rune::{AppHandle, Shortcut, Tray, TrayError, TrayEvent, TrayIcon, TrayItem, TraySpec};

use crate::state::State;

const MENU_BAR: &[u8] = include_bytes!("../../assets/tray/menu-bar.png");
const IDLE: &[u8] = include_bytes!("../../assets/tray/idle.png");
const RECORDING: &[u8] = include_bytes!("../../assets/tray/recording.png");

const RED: [u8; 3] = [0xff, 0x5a, 0x5f];
const AMBER: [u8; 3] = [0xfe, 0xbc, 0x2e];
const MINT: [u8; 3] = [0x7d, 0xd3, 0xa0];
/// Side of a drawn icon in pixels, two per point.
const SIDE: u32 = 36;

/// What the icon tells at a glance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glance {
    Waiting,
    Recording,
    /// A transcript or a summary is being made. The ring stands still: redrawing the menu bar
    /// many times a second is dear.
    Working,
    Listening,
    /// The user is in a call that is not recorded.
    Unrecorded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Record,
    Open,
    LastCall,
    Settings,
    Update,
    Quit,
}

/// A line of the menu with the shortcut shown next to it.
pub struct Line {
    pub choice: Choice,
    pub name: String,
    pub keys: String,
}

/// The icon in the menu bar or the notification area.
pub struct TrayHandle {
    tray: Tray,
    glance: Glance,
    words: String,
    menu: Vec<String>,
}

impl TrayHandle {
    pub fn new(app: &AppHandle<State>) -> Result<Self, TrayError> {
        let app = app.clone();
        let spec = TraySpec::new("yadacall", "YadaCall", icon(Glance::Waiting)?)
            .tooltip("YadaCall")
            .menu_on_primary_click(cfg!(target_os = "linux"));
        let tray = Tray::new(spec, move |event| match event {
            TrayEvent::Activate { .. } => app.update(|s, _| s.toggle_panel()),
            TrayEvent::Menu(id) => {
                if let Some(choice) = Choice::ALL.into_iter().find(|choice| choice.id() == id) {
                    app.update(move |s, tx| s.choose(choice, tx));
                }
            }
            _ => {}
        })?;
        Ok(Self {
            tray,
            glance: Glance::Waiting,
            words: String::new(),
            menu: Vec::new(),
        })
    }

    /// Shows the state, with a few words next to the icon where there is room for them.
    pub fn show(&mut self, glance: Glance, words: String) {
        if self.glance != glance {
            self.glance = glance;
            let changed = icon(glance).and_then(|icon| self.tray.set_icon(icon));
            if let Err(error) = changed {
                tracing::warn!(%error, "could not change the tray icon");
            }
        }
        if self.words == words {
            return;
        }
        if cfg!(target_os = "macos") {
            self.tray.set_title(words.clone());
        } else if words.is_empty() {
            self.tray.set_tooltip("YadaCall");
        } else {
            self.tray.set_tooltip(format!("YadaCall · {words}"));
        }
        self.words = words;
    }

    pub fn set_menu(&mut self, lines: Vec<Line>) {
        let names: Vec<_> = lines
            .iter()
            .map(|line| format!("{}{}", line.name, line.keys))
            .collect();
        if self.menu == names {
            return;
        }
        self.menu = names;
        let mut items = Vec::new();
        for line in lines {
            if line.choice == Choice::Settings {
                items.push(TrayItem::Separator);
            }
            let item = TrayItem::action(line.choice.id(), line.name);
            items.push(match line.keys.parse::<Shortcut>() {
                Ok(keys) => item.key_equivalent(keys),
                Err(_) => item,
            });
        }
        self.tray.set_menu(items);
    }

    /// Where the icon is, in physical pixels.
    pub fn rect(&self) -> Option<[i32; 4]> {
        self.tray.rect()
    }
}

impl Choice {
    const ALL: [Self; 6] = [
        Self::Record,
        Self::Open,
        Self::LastCall,
        Self::Settings,
        Self::Update,
        Self::Quit,
    ];

    fn id(self) -> &'static str {
        match self {
            Self::Record => "record",
            Self::Open => "open",
            Self::LastCall => "last-call",
            Self::Settings => "settings",
            Self::Update => "update",
            Self::Quit => "quit",
        }
    }
}

fn icon(glance: Glance) -> Result<TrayIcon, TrayError> {
    let menu_bar = cfg!(target_os = "macos");
    Ok(match glance {
        Glance::Waiting if menu_bar => TrayIcon::from_png(MENU_BAR)?
            .point_size(18.0, 18.0)
            .template(true),
        Glance::Recording if menu_bar => drawn(RED, |x, y| disc(x, y, 7.0)),
        Glance::Waiting | Glance::Listening if !menu_bar => TrayIcon::from_png(IDLE)?,
        Glance::Recording => TrayIcon::from_png(RECORDING)?,
        Glance::Working => drawn([0xff; 3], ring).template(true),
        Glance::Unrecorded => drawn(AMBER, |x, y| disc(x, y, 7.0)),
        Glance::Waiting | Glance::Listening => drawn(MINT, bars),
    })
}

/// Draws an icon from how much of the pixel at a place, counted from the centre, is covered.
fn drawn(color: [u8; 3], cover: impl Fn(f32, f32) -> f32) -> TrayIcon {
    let half = SIDE as f32 / 2.0;
    let mut pixels = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let covered = cover(x as f32 + 0.5 - half, y as f32 + 0.5 - half).clamp(0.0, 1.0);
            pixels.extend(color);
            pixels.push((covered * 255.0) as u8);
        }
    }
    TrayIcon::rgba(SIDE, SIDE, pixels).point_size(18.0, 18.0)
}

fn disc(x: f32, y: f32, radius: f32) -> f32 {
    radius - x.hypot(y) + 0.5
}

/// Three quarters of a ring.
fn ring(x: f32, y: f32) -> f32 {
    if x > 0.0 && y < 0.0 {
        0.0
    } else {
        2.0 - (x.hypot(y) - 10.0).abs()
    }
}

fn bars(x: f32, y: f32) -> f32 {
    const HEIGHTS: [f32; 5] = [8.0, 14.0, 12.0, 10.0, 16.0];
    let slot = (x / 6.0).round();
    let Some(height) = HEIGHTS.get((slot + 2.0) as usize).filter(|_| slot >= -2.0) else {
        return 0.0;
    };
    let above = (y.abs() - (height - 2.0)).max(0.0);
    2.5 - (x - slot * 6.0).hypot(above)
}
