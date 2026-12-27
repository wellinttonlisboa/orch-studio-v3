import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { Sprint } from "@/domain/sprints/sprint";

type Move = { from: Sprint | null; to: Sprint | null };

/** Takes a card out of its sprint and puts it in another, or in none. */
export function useMoveCardToSprint(projectId: string, cardId: string) {
  const { sprint } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: async ({ from, to }: Move) => {
      const card = { projectId, cardId };
      if (to) {
        await sprint.linkCard(to.scope, to.projectId, to.id, card);
      }
      if (from) {
        await sprint.unlinkCard(from.scope, from.projectId, from.id, card);
      }
    },
    onSettled: () => queryClient.invalidateQueries({ queryKey: ["sprints"] }),
  });
}
