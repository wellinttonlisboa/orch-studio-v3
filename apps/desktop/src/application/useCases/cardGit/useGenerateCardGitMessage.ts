import { useMutation } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Asks for a suggested commit message of a card worktree. */
export function useGenerateCardGitMessage(projectId: string | null, cardId: string | null) {
  const { cardGit } = useGateways();
  return useMutation({
    mutationFn: () => cardGit.generateMessage(projectId as string, cardId as string),
  });
}
