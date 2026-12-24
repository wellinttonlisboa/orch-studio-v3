import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import { cardArtifactQueryKey } from "@/application/useCases/cardOrchestration/cardArtifactQueryKey";

/** Loads a card artifact from the orchestration store. */
export function useCardArtifact(projectId: string, cardId: string, relativePath: string) {
  const { cardOrchestration } = useGateways();
  return useQuery({
    queryKey: cardArtifactQueryKey(projectId, cardId, relativePath),
    queryFn: () => cardOrchestration.readArtifact(projectId, cardId, relativePath),
    enabled: Boolean(projectId && cardId && relativePath),
  });
}
