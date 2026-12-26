import { useMutation } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useSyncAgentRules() {
  const { agent } = useGateways();
  return useMutation({
    mutationFn: (input: { projectId: string; agentKind?: string | null }) =>
      agent.syncAgentRules(input.projectId, input.agentKind ?? null),
  });
}
