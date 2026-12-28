//! Writes Code Studio contract TypeScript types to stdout (for `apps/desktop` bindings).

#![allow(unused_crate_dependencies)]

use std::io::{self, Write};

use specta_typescript::Typescript;
use specta_util::Remapper;

fn main() -> io::Result<()> {
    let types = Remapper::new()
        .dangerous_bigints_as_number()
        .remap_types(contracts::specta_export::type_collection());
    let ts = Typescript::default()
        .export(&types, specta_serde::Format)
        .expect("specta typescript export");
    let mut stdout = io::stdout().lock();
    writeln!(
        stdout,
        "// Code Studio API contract types (HTTP desktop transport).\n// Regenerate: cargo run -p contracts --bin export_bindings --features export-bindings > apps/desktop/src/infrastructure/generated/bindings.ts\n"
    )?;
    write!(stdout, "{ts}")?;
    Ok(())
}
