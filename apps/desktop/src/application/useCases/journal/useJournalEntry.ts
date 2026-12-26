import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useJournalEntry(entryId: string | null) {
  const { journal } = useGateways();
  return useQuery({
    queryKey: ["journal-entry", journal.kind, entryId],
    enabled: Boolean(entryId),
    queryFn: () => journal.getEntry(entryId as string),
  });
}
