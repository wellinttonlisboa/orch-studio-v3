import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Creates an initiative and drafts the contract. */
export function useCreateInitiative() {
  const { initiative } = useGateways();
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: {
      title?: string;
      workspaceId: string;
      projectIds: string[];
      prompt: string;
      providerSlug: string;
    }) => initiative.createInitiative(input),
    meta: { announceFailure: true },
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: ["initiatives"] });
    },
  });
}
