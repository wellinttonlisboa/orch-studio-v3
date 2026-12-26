//! Writes Orch contract TypeScript types to stdout (for `apps/desktop` bindings).

use std::io::{self, Write};

use specta_typescript::Typescript;
use specta_util::Remapper;

const LEGACY_ALIASES: &str = r#"
// Back-compat aliases for desktop mappers (specta exports the canonical DTO names).
export type DetectedAgentDto_Serialize = DetectedAgentDto;
export type InstalledAgentsSnapshotDto_Serialize = InstalledAgentsSnapshotDto;
export type CompleteCardReleaseDto_Serialize = CompleteCardReleaseDto;
export type PromoteCardToProductionDto_Serialize = PromoteCardToProductionDto;
export type VaultSecretMetadataDto = SecretMetadataDto;
export type UpsertVaultSecretBodyDto = UpsertSecretBody;
export type EvaluateInteractivePermissionBodyDto = EvaluateInteractivePermissionBody;
export type DecideInteractiveApprovalBodyDto = DecideInteractiveApprovalBody;
"#;

fn main() -> io::Result<()> {
    let types = Remapper::new()
        .dangerous_bigints_as_number()
        .remap_types(orch_contracts::specta_export::type_collection());
    let ts = Typescript::default()
        .with_raw(LEGACY_ALIASES)
        .export(&types, specta_serde::Format)
        .expect("specta typescript export");
    let mut stdout = io::stdout().lock();
    writeln!(
        stdout,
        "// Orch API contract types (HTTP desktop transport).\n// Regenerate: cargo run -p orch-contracts --bin export_bindings --features export-bindings > apps/desktop/src/infrastructure/generated/bindings.ts\n"
    )?;
    write!(stdout, "{ts}")?;
    Ok(())
}
