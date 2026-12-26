import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useRagStatus(projectId: string | null) {
  const { rag } = useGateways();
  return useQuery({
    queryKey: ["ragStatus", projectId, rag.kind],
    enabled: Boolean(projectId),
    queryFn: () => rag.getRagStatus(projectId as string),
  });
}
