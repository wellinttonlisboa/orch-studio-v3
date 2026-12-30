import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Stops every child run. Worktrees and Draft PRs stay. */
export function useStopInitiative() {
  const { initiative } = useGateways();
  const client = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => initiative.stopInitiative(id),
    meta: { announceFailure: true },
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: ["initiatives"] });
      void client.invalidateQueries({ queryKey: ["agent-run", "working"] });
    },
  });
}
