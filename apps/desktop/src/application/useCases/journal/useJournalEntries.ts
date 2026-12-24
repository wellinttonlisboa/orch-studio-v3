import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { ListJournalEntriesInput } from "@/application/ports/journalGateway";

export function useJournalEntries(input: ListJournalEntriesInput = {}) {
  const { journal } = useGateways();
  return useQuery({
    queryKey: ["journal-entries", journal.kind, input],
    queryFn: () => journal.listEntries(input),
  });
}
