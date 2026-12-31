import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { WorktreeProjectSettings } from "@/domain/worktree/worktreeProjectSettings";

/** Writes Worktree on create and copy-on-write. */
export function useSaveWorktreeSettings(projectId: string | null) {
  const { worktree } = useGateways();
  const client = useQueryClient();
  return useMutation({
    mutationFn: (settings: WorktreeProjectSettings) =>
      worktree.saveWorktreeSettings(projectId as string, settings),
    meta: { announceFailure: true },
    onSuccess: async () => {
      await client.invalidateQueries({ queryKey: ["worktree", "settings", projectId] });
    },
  });
}
