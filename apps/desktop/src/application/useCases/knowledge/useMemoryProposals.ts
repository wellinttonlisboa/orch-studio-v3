import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { knowledgeQueryKeys } from "@/application/useCases/knowledge/knowledgeQueryKeys";

/** What agents learned and waits for a person. */
export function useMemoryProposals(projectId: string) {
  const { knowledge } = useGateways();
  return useQuery({
    queryKey: [...knowledgeQueryKeys.proposals(projectId), knowledge.kind],
    queryFn: () => knowledge.listProposals(projectId),
  });
}
