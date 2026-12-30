import type { Initiative } from "@/domain/initiative/initiative";
import type { InitiativeStatus } from "@/domain/initiative/initiativeStatus";
import type { InitiativeDto } from "@/infrastructure/generated/bindings";
import { mapChangesetEntry } from "@/infrastructure/transport/mappers/changesetEntryMapper";
import { mapChildCard } from "@/infrastructure/transport/mappers/childCardMapper";
import { mapContractCheck } from "@/infrastructure/transport/mappers/contractCheckMapper";
import { mapInitiativeNote } from "@/infrastructure/transport/mappers/initiativeNoteMapper";
import { mapSharedContract } from "@/infrastructure/transport/mappers/sharedContractMapper";

function statusOf(value: string): InitiativeStatus {
  if (
    value === "planning" ||
    value === "awaiting_contract_approval" ||
    value === "running" ||
    value === "reviewing_changeset" ||
    value === "done" ||
    value === "canceled" ||
    value === "stopped"
  ) {
    return value;
  }
  return "planning";
}

/** Maps an initiative DTO to the domain. */
export function mapInitiative(dto: InitiativeDto): Initiative {
  return {
    id: dto.id,
    title: dto.title,
    workspaceId: dto.workspace_id,
    projectIds: dto.project_ids,
    prompt: dto.prompt,
    status: statusOf(dto.status),
    contracts: dto.contracts.map(mapSharedContract),
    checks: dto.checks.map(mapContractCheck),
    children: dto.children.map(mapChildCard),
    changeset: dto.changeset.map(mapChangesetEntry),
    feedback: dto.feedback ?? null,
    providerSlug: dto.provider_slug,
    createdAtUnixMs: dto.created_at_unix_ms ?? 0,
    approvedAtUnixMs: dto.approved_at_unix_ms ?? null,
    registryCommit: dto.registry_commit ?? null,
    reposDone: dto.repos_done,
    currentWave: dto.current_wave,
    notes: (dto.notes ?? []).map(mapInitiativeNote),
  };
}
