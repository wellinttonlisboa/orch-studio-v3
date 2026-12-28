import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** What was done in every project, and what agents learned. */
export function useWorkOverview() {
  const { overview } = useGateways();
  return useQuery({
    queryKey: ["overview", overview.kind],
    queryFn: () => overview.getWorkOverview(),
    refetchInterval: 30_000,
  });
}
