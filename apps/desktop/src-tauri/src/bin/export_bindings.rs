//! Generates TypeScript IPC bindings for the v3 contract (run via `cargo run -p orch-desktop --bin export_bindings`).

use orch_desktop_lib::commands;
use specta_typescript::Typescript;
use tauri_specta::{Builder, collect_commands};

fn main() {
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/generated/bindings.ts");
    std::fs::create_dir_all(out.parent().expect("bindings parent directory"))
        .expect("create generated output directory");

    let builder = Builder::<tauri::Wry>::new().commands(collect_commands![
        commands::get_system_health,
        commands::detect_installed_agents,
        commands::list_projects,
    ]);

    builder.export(Typescript::default(), &out).expect("export TypeScript bindings");
}
