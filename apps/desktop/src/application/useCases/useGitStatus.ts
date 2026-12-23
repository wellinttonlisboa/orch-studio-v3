import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useGitStatus(projectId: string | null) {
  const { git } = useGateways();
  return useQuery({
    queryKey: ["git-status", projectId, git.kind],
    enabled: Boolean(projectId),
    queryFn: () => git.getStatus(projectId as string),
  });
}

export function useStageFiles(projectId: string | null) {
  const { git } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (paths: string[]) => git.stage(projectId as string, paths),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["git-status", projectId, git.kind] });
    },
  });
}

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
