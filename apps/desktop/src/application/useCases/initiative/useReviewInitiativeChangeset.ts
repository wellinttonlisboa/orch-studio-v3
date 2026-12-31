import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Marks the linked changeset as reviewed. */
export function useReviewInitiativeChangeset() {
  const { initiative } = useGateways();
  const client = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => initiative.reviewChangeset(id),
    meta: { announceFailure: true },
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: ["initiatives"] });
    },
  });
}
