import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useUnstageFiles(projectId: string | null) {
  const { git } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (paths: string[]) => git.unstage(projectId as string, paths),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["git-status", projectId, git.kind] });
    },
  });
}
