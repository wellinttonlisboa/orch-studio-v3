import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { cardChecksQueryKey } from "@/application/useCases/cardOrchestration/cardChecksQueryKey";
import type { CardChecks } from "@/domain/board/cardChecks";

type Tick = { itemId: string; checked: boolean };

/** Says that a requirement is fine. The box does not wait for the answer. */
export function useTickChecklistItem(projectId: string, cardId: string) {
  const { cardOrchestration } = useGateways();
  const client = useQueryClient();
  const queryKey = cardChecksQueryKey(projectId, cardId);
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: ({ itemId, checked }: Tick) =>
      cardOrchestration.tickChecklistItem(projectId, cardId, itemId, checked),
    onMutate: async ({ itemId, checked }) => {
      await client.cancelQueries({ queryKey });
      client.setQueryData<CardChecks>(
        queryKey,
        (own) =>
          own && {
            ...own,
            checklist: own.checklist.map((item) =>
              item.id === itemId ? { ...item, checked } : item,
            ),
          },
      );
    },
    onSettled: () => client.invalidateQueries({ queryKey }),
  });
}
