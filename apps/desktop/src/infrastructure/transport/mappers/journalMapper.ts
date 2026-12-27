import type { JournalEntry } from "@/domain/journal/journalEntry";
import type { JournalEntryDto } from "@/infrastructure/generated/bindings";
import { mapActivityText } from "@/infrastructure/transport/mappers/activityTextMapper";

export function mapJournalEntry(dto: JournalEntryDto): JournalEntry {
  return {
    id: dto.id,
    source: dto.source,
    actorKind: dto.actor_kind,
    actorName: dto.actor_name,
    commandOrTitle: mapActivityText(dto.command_or_title),
    workingDirectory: dto.working_directory,
    gitBranch: dto.git_branch ?? null,
    cliProvider: dto.cli_provider ?? null,
    scope: dto.scope ?? null,
    projectId: dto.project_id ?? null,
    cardId: dto.card_id ?? null,
    terminalId: dto.terminal_id ?? null,
    agentProfileId: dto.agent_profile_id ?? null,
    stage: dto.stage ?? null,
    status: dto.status,
    exitCode: dto.exit_code ?? null,
    durationMs: dto.duration_ms ?? null,
    costUsd: dto.cost_usd ?? null,
    costUsdMicros: dto.cost_usd_micros ?? null,
    inputTokens: dto.input_tokens ?? null,
    outputTokens: dto.output_tokens ?? null,
    cacheReadTokens: dto.cache_read_tokens ?? null,
    outputSummary: dto.output_summary ? mapActivityText(dto.output_summary) : null,
    createdAtUnixMs: dto.created_at_unix_ms,
  };
}
