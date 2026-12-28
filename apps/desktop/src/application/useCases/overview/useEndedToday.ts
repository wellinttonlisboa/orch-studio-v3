import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** The last runs that ended today, at most `limit`. */
export function useEndedToday(limit: number) {
  const { overview } = useGateways();
  return useQuery({
    queryKey: ["overview", "ended", overview.kind, limit],
    queryFn: () => overview.listEndedToday(limit),
    refetchInterval: 30_000,
    // The rows in sight stay while more of them come.
    placeholderData: keepPreviousData,
  });
}
