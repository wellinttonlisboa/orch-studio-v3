import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Sends the contract back to the planning agent. */
export function useRequestInitiativeChanges() {
  const { initiative } = useGateways();
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: { id: string; feedback: string }) =>
      initiative.requestChanges(input.id, input.feedback),
    meta: { announceFailure: true },
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: ["initiatives"] });
    },
  });
}
