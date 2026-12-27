import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { knowledgeQueryKeys } from "@/application/useCases/knowledge/knowledgeQueryKeys";

export function useMemories(projectId: string | null) {
  const { knowledge } = useGateways();
  return useQuery({
    queryKey: [...knowledgeQueryKeys.memories(projectId), knowledge.kind],
    enabled: projectId !== null,
    queryFn: () => knowledge.listMemories(projectId as string),
  });
}
