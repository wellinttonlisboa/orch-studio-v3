import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { ListJournalEntriesInput } from "@/application/ports/journalGateway";

export function useJournalEntries(input: ListJournalEntriesInput = {}) {
  const { journal } = useGateways();
  return useQuery({
    queryKey: ["journal-entries", journal.kind, input],
    queryFn: () => journal.listEntries(input),
  });
}
