import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** What was done, and what agents learned. `projectId` keeps only that project. */
export function useWorkOverview(projectId?: string | null) {
  const { overview } = useGateways();
  return useQuery({
    queryKey: ["overview", overview.kind, projectId ?? null],
    queryFn: () => overview.getWorkOverview(projectId),
    refetchInterval: 30_000,
  });
}
