import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { knowledgeQueryKeys } from "@/application/useCases/knowledge/knowledgeQueryKeys";

/** Finds words in everything that is known about a project. */
export function useKnowledgeSearch(projectId: string, text: string) {
  const { knowledge } = useGateways();
  return useQuery({
    queryKey: [...knowledgeQueryKeys.searches(projectId), text, knowledge.kind],
    enabled: text !== "",
    placeholderData: keepPreviousData,
    // The files of the project change without telling.
    staleTime: 0,
    queryFn: () => knowledge.search(projectId, text),
  });
}
