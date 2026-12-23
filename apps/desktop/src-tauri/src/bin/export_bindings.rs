//! Generates TypeScript IPC bindings.

use orch_desktop_lib::commands;
use specta_typescript::Typescript;
use tauri_specta::{collect_commands, Builder};

fn main() {
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../src/infrastructure/generated/bindings.ts");
    std::fs::create_dir_all(out.parent().expect("parent")).expect("mkdir");

    let builder = Builder::<tauri::Wry>::new().commands(collect_commands![
        commands::health::get_system_health,
        commands::agents::detect_installed_agents,
        commands::projects::list_projects,
    ]);

    builder
        .export(Typescript::default(), &out)
        .expect("export TypeScript bindings");
}
