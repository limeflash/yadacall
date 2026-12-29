mod keys;

use std::time::Duration;

use rune::{App, AppSpec, QuitResponse, Titlebar};

use crate::components::mascot;
use crate::components::shell::HEADER_HEIGHT;
use crate::overlays::mini::MiniWindow;
use crate::overlays::panel::PanelWindow;
use crate::overlays::pill::PillWindow;
use crate::platform::{autostart, notices};
use crate::screens;
use crate::state::{Desk, Places, State};
use crate::theme::fonts;

pub const APP_ID: &str = "app.yadacall.desktop";
const WINDOW: (f32, f32) = (640.0, 720.0);
const MIN_WINDOW: (f32, f32) = (560.0, 560.0);

pub fn run() {
    rune::set_app_id(APP_ID);
    if !rune::is_headless() && !rune::single_instance(APP_ID) {
        return;
    }
    let spec = AppSpec {
        min_size: Some(MIN_WINDOW),
        fonts: fonts::FILES,
        families: fonts::FAMILIES,
        setup: Some(|s: &mut State, waker| {
            mascot::load(waker);
            s.start();
        }),
        on_key: Some(keys::on_key),
        scenes: screens::SCENES,
        ..AppSpec::without_init("YadaCall", WINDOW, screens::view)
    };
    let mut app = App::new(spec);
    let handle = app.handle();
    let places = if rune::is_headless() {
        Places::default()
    } else {
        Places::load()
    };
    let pill = PillWindow::new(&mut app);
    let desk = Desk::new(
        PanelWindow::new(&mut app),
        MiniWindow::new(&mut app),
        places,
    );
    if !rune::is_headless() {
        notices::listen(&handle, APP_ID);
    }
    if let Some(place) = places.main {
        app = app.window_placement(place.into());
    }
    if autostart::is_hidden_start() {
        app = app.windowless();
    }
    app.init(move || State::new(handle, pill, desk))
        .titlebar(Titlebar::new(HEADER_HEIGHT))
        .keep_running()
        .modifier_keys()
        .allow_unmodified_shortcuts()
        .on_key_capture(State::capture_key)
        .on_key_up_capture(State::capture_modifier)
        .release_gpu_when_closed()
        .on_focus(|s, focused, _| s.main_focused(focused))
        .on_placement(|s, placement, _| {
            s.main_moved(&placement);
            false
        })
        .on_reopen(|s, _, _| {
            s.open_window();
            true
        })
        .on_quit_request(|s, _| {
            if s.may_quit() {
                QuitResponse::Quit
            } else {
                QuitResponse::Defer
            }
        })
        .on_quit(|s, _| s.stop())
        .settle_ready(Duration::from_secs(10), State::is_settled)
        .run();
}
