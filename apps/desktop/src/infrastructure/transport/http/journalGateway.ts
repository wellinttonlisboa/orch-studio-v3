import type { JournalGateway, ListJournalEntriesInput } from "@/application/ports/journalGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { JournalEntryDto } from "@/infrastructure/generated/bindings";
import { apiUrl, getJson, resolveApiBaseUrl } from "@/infrastructure/transport/http/client";
import { mapJournalEntry } from "@/infrastructure/transport/mappers/journalMapper";

function journalEntriesUrl(baseUrl: string, input: ListJournalEntriesInput = {}): string {
  const params = new URLSearchParams();
  if (input.search) {
    params.set("search", input.search);
  }
  for (const id of input.projectIds ?? []) {
    params.append("project_ids", id);
  }
  for (const id of input.cardIds ?? []) {
    params.append("card_ids", id);
  }
  if (input.actorKind) {
    params.set("actor_kind", input.actorKind);
  }
  for (const source of input.sources ?? []) {
    params.append("sources", source);
  }
  if (input.cliProvider) {
    params.set("cli_provider", input.cliProvider);
  }
  if (input.agentProfileId) {
    params.set("agent_profile_id", input.agentProfileId);
  }
  if (input.stage) {
    params.set("stage", input.stage);
  }
  if (input.window) {
    params.set("window", input.window);
  }
  if (input.nowUnixMs != null) {
    params.set("now_unix_ms", String(input.nowUnixMs));
  }
  if (input.sort) {
    params.set("sort", input.sort);
  }
  if (input.limit != null) {
    params.set("limit", String(input.limit));
  }
  if (input.offset != null) {
    params.set("offset", String(input.offset));
  }
  const qs = params.toString();
  return apiUrl(`/api/journal/entries${qs ? `?${qs}` : ""}`, baseUrl);
}

export function createHttpJournalGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): JournalGateway {
  return {
    kind,
    async listEntries(input = {}) {
      const rows = await getJson<JournalEntryDto[]>(journalEntriesUrl(baseUrl, input));
      return rows.map(mapJournalEntry);
    },
    async getEntry(entryId) {
      const dto = await getJson<JournalEntryDto>(
        apiUrl(`/api/journal/entries/${encodeURIComponent(entryId)}`, baseUrl),
      );
      return mapJournalEntry(dto);
    },
  };
}
