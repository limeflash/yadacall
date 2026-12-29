use std::path::Path;

use rune_update::win_install::resources::{Resources, embed};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var_os("CARGO_CFG_WINDOWS").is_none() {
        return;
    }
    let resources = Resources::new(
        Path::new("assets/icon/icon.ico"),
        Path::new("bundle/app.manifest"),
        "yadacall-desktop.exe",
        env!("CARGO_PKG_VERSION"),
    )
    .names("YadaCall", "YadaCall", "YadaCall contributors");
    if let Err(error) = embed(&resources) {
        panic!("{error}");
    }
}
