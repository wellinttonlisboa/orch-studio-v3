//! Orch Studio desktop binary entrypoint.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    orch_desktop_lib::run();
}
