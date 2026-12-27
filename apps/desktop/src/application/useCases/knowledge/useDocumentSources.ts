import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { knowledgeQueryKeys } from "@/application/useCases/knowledge/knowledgeQueryKeys";

export function useDocumentSources(projectId: string | null) {
  const { knowledge } = useGateways();
  return useQuery({
    queryKey: [...knowledgeQueryKeys.documents(projectId), knowledge.kind],
    enabled: projectId !== null,
    queryFn: () => knowledge.documentSources(projectId as string),
  });
}
