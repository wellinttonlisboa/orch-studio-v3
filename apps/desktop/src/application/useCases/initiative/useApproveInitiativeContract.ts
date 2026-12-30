import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Approves the shared contract and starts child cards. */
export function useApproveInitiativeContract() {
  const { initiative } = useGateways();
  const client = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => initiative.approveContract(id),
    meta: { announceFailure: true },
    onSuccess: (updated) => {
      client.setQueryData(["initiatives", initiative.kind, updated.id], updated);
      void client.invalidateQueries({ queryKey: ["initiatives"] });
      void client.invalidateQueries({ queryKey: ["agent-run", "working"] });
      void client.invalidateQueries({ queryKey: ["board"] });
    },
  });
}
