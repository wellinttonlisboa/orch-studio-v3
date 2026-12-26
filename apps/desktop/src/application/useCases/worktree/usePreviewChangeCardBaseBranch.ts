import { useMutation } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function usePreviewChangeCardBaseBranch(projectId: string | null, cardId: string | null) {
  const { worktree } = useGateways();

  return useMutation({
    mutationFn: (newBaseBranch: string) =>
      worktree.previewChangeBaseBranch(projectId as string, cardId as string, newBaseBranch),
  });
}
