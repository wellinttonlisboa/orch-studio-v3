import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useRules(projectId: string | null) {
  const { knowledge } = useGateways();
  return useQuery({
    queryKey: ["rules", projectId, knowledge.kind],
    enabled: Boolean(projectId),
    queryFn: () => knowledge.listRules(projectId as string),
  });
}
