import type { TransportKind } from "@/application/ports/systemGateway";
import type { JournalEntry } from "@/domain/journal/journalEntry";

export type ListJournalEntriesInput = {
  search?: string | null;
  projectIds?: string[];
  cardIds?: string[];
  actorKind?: string | null;
  sources?: string[];
  cliProvider?: string | null;
  agentProfileId?: string | null;
  stage?: string | null;
  window?: string | null;
  nowUnixMs?: number | null;
  sort?: string | null;
  limit?: number;
  offset?: number;
};

/** Port for command journal read models. */
export interface JournalGateway {
  readonly kind: TransportKind;
  listEntries(input?: ListJournalEntriesInput): Promise<JournalEntry[]>;
  getEntry(entryId: string): Promise<JournalEntry>;
}
