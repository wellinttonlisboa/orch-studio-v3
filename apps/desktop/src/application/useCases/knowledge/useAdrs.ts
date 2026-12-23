import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useAdrs(projectId: string | null) {
  const { knowledge } = useGateways();
  return useQuery({
    queryKey: ["adrs", projectId, knowledge.kind],
    enabled: Boolean(projectId),
    queryFn: () => knowledge.listAdrs(projectId as string),
  });
}
