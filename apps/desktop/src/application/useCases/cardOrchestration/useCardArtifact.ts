import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

function artifactKey(projectId: string, cardId: string, relativePath: string) {
  return ["card-artifact", projectId, cardId, relativePath] as const;
}

export function useCardArtifact(projectId: string, cardId: string, relativePath: string) {
  const { cardOrchestration } = useGateways();
  return useQuery({
    queryKey: artifactKey(projectId, cardId, relativePath),
    queryFn: () => cardOrchestration.readArtifact(projectId, cardId, relativePath),
    enabled: Boolean(projectId && cardId && relativePath),
  });
}

export function useSaveCardArtifact(projectId: string, cardId: string, relativePath: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (content: string) =>
      cardOrchestration.saveArtifact(projectId, cardId, relativePath, content),
    onSuccess: () => {
      void queryClient.invalidateQueries({
        queryKey: artifactKey(projectId, cardId, relativePath),
      });
      void queryClient.invalidateQueries({ queryKey: ["card-reconcile", projectId, cardId] });
    },
  });
}
