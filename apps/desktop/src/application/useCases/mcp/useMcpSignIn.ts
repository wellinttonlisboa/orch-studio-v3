import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { mcpQueryKeys } from "@/application/useCases/mcp/mcpQueryKeys";
import type { McpSignInRequest } from "@/domain/mcp/mcp";
import type { McpServerRef } from "@/domain/mcp/mcpServerRef";

const POLL_MS = 1_500;

/** Follows a sign-in from the first page to its end. */
export function useMcpSignIn(ref: McpServerRef) {
  const { mcp, externalLinks } = useGateways();
  const queryClient = useQueryClient();
  const queryKey = mcpQueryKeys.signIn(ref);

  const begin = useMutation({
    mutationFn: (request: McpSignInRequest) => mcp.beginMcpSignIn(ref, request),
    onSuccess: async (signIn) => {
      queryClient.setQueryData(queryKey, signIn);
      await externalLinks.open(signIn.link);
    },
  });
  const progress = useQuery({
    queryKey,
    queryFn: () => mcp.getMcpSignIn(ref),
    enabled: begin.isSuccess,
    gcTime: 0,
    refetchInterval: ({ state }) =>
      state.data?.state === "waiting" || state.data?.state === "checking" ? POLL_MS : false,
  });
  const finish = useMutation({
    mutationFn: (address: string) => mcp.finishMcpSignIn(ref, address),
    onSuccess: () => queryClient.invalidateQueries({ queryKey }),
  });
  const cancel = useMutation({ mutationFn: () => mcp.cancelMcpSignIn(ref) });
  return { begin, progress: begin.isSuccess ? progress.data : undefined, finish, cancel };
}
