import type { JournalGateway } from "@/application/ports/journalGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import { mapJournalEntry } from "@/infrastructure/transport/mappers/journalMapper";

export function createTauriJournalGateway(kind: TransportKind): JournalGateway {
  return {
    kind,
    async listEntries(input = {}) {
      const rows = await commands.listJournalEntries({
        search: input.search ?? null,
        project_ids: input.projectIds ?? [],
        card_ids: input.cardIds ?? [],
        actor_kind: input.actorKind ?? null,
        sources: input.sources ?? [],
        cli_provider: input.cliProvider ?? null,
        sort: input.sort ?? null,
        limit: input.limit ?? null,
        offset: input.offset ?? null,
      });
      return rows.map(mapJournalEntry);
    },
    async getEntry(entryId) {
      const dto = await commands.getJournalEntry(entryId);
      return mapJournalEntry(dto);
    },
  };
}
