#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

mod app;
mod components;
mod format;
mod logging;
mod mcp;
mod overlays;
mod platform;
mod screens;
mod services;
mod state;
mod theme;

fn main() -> ExitCode {
    platform::updates::run_if_asked();
    if mcp::is_asked() {
        return match mcp::run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("YadaCall MCP: {error}");
                ExitCode::FAILURE
            }
        };
    }
    rune::handoff::init();
    rune::prewarm_gpu();
    let _log = logging::init();
    app::run();
    ExitCode::SUCCESS
}
