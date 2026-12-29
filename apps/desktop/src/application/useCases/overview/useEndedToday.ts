import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** The last runs that ended today, at most `limit`. `projectId` keeps only that project. */
export function useEndedToday(limit: number, projectId?: string | null) {
  const { overview } = useGateways();
  return useQuery({
    queryKey: ["overview", "ended", overview.kind, limit, projectId ?? null],
    queryFn: () => overview.listEndedToday(limit, projectId),
    refetchInterval: 30_000,
    // The rows in sight stay while more of them come.
    placeholderData: keepPreviousData,
  });
}
