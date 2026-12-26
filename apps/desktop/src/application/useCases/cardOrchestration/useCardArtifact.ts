import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { cardArtifactQueryKey } from "@/application/useCases/cardOrchestration/cardArtifactQueryKey";

type UseCardArtifactOptions = {
  enabled?: boolean;
};

/** Loads a card artifact from the orchestration store. */
export function useCardArtifact(
  projectId: string,
  cardId: string,
  relativePath: string,
  options: UseCardArtifactOptions = {},
) {
  const { cardOrchestration } = useGateways();
  const gateEnabled = options.enabled ?? true;
  return useQuery({
    queryKey: cardArtifactQueryKey(projectId, cardId, relativePath),
    queryFn: () => cardOrchestration.readArtifact(projectId, cardId, relativePath),
    enabled: Boolean(projectId && cardId && relativePath && gateEnabled),
  });
}
