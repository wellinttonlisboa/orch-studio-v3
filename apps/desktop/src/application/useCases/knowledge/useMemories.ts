import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useMemories(projectId: string | null, tag?: string) {
  const { knowledge } = useGateways();
  return useQuery({
    queryKey: ["memories", projectId, tag ?? "", knowledge.kind],
    enabled: Boolean(projectId),
    queryFn: () => knowledge.listMemories(projectId as string, tag),
  });
}
