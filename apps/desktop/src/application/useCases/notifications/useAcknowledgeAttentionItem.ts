import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useAcknowledgeAttentionItem(projectId: string | null) {
  const { notifications } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (itemId: string) => notifications.acknowledgeAttentionItem(itemId),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ["project-attention", projectId] });
      void queryClient.invalidateQueries({ queryKey: ["attention"] });
    },
  });
}
