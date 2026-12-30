import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Cancels the initiative after confirmation and rolls back. */
export function useCancelInitiative() {
  const { initiative } = useGateways();
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: { id: string; confirmed: boolean }) =>
      initiative.cancelInitiative(input.id, input.confirmed),
    meta: { announceFailure: true },
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: ["initiatives"] });
      void client.invalidateQueries({ queryKey: ["agent-run", "working"] });
      void client.invalidateQueries({ queryKey: ["board"] });
    },
  });
}
