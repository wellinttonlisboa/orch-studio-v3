import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useCommitChanges(projectId: string | null) {
  const { git } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (message: string) => git.commit(projectId as string, message),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["git-status", projectId, git.kind] });
    },
  });
}
