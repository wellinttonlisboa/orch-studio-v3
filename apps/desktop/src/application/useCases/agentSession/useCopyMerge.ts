import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { copyMergeQueryKey } from "@/application/useCases/agentSession/copyMergeQueryKey";
import type { AgentSession } from "@/domain/agentSession/agentSession";

/** How the copy of a conversation comes together with the project as it is now. */
export function useCopyMerge(session: AgentSession, enabled: boolean) {
  const { copyMerge } = useGateways();
  return useQuery({
    // When the agent ends there may be proposals.
    queryKey: [...copyMergeQueryKey(session.id), session.run?.id ?? null],
    enabled: enabled && session.copyBranch !== null,
    // The person may change the project in another window.
    refetchOnWindowFocus: "always",
    placeholderData: keepPreviousData,
    queryFn: () => copyMerge.read(session.id),
  });
}
