//! Generates TypeScript IPC bindings.

use orch_desktop_lib::ipc_builder::ipc_builder;
use specta_typescript::Typescript;

fn main() {
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../src/infrastructure/generated/bindings.ts");
    std::fs::create_dir_all(out.parent().expect("parent")).expect("mkdir");

    ipc_builder().export(Typescript::default(), &out).expect("export TypeScript bindings");
}
