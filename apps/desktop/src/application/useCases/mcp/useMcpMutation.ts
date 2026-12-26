import { useMutation, useQueryClient } from "@tanstack/react-query";
import { mcpQueryKeys } from "@/application/useCases/mcp/mcpQueryKeys";

/** A change to the servers: says why it failed and refreshes the list either way. */
export function useMcpMutation<Input, Output>(change: (input: Input) => Promise<Output>) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: change,
    meta: { announceFailure: true },
    onSettled: () => queryClient.invalidateQueries({ queryKey: mcpQueryKeys.servers }),
  });
}
