import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect } from "react";
import { useGateways } from "@/application/gateways";

export const detectedAgentsKey = (transport: string) => ["agents-detected", transport] as const;

export function useDetectedAgents() {
  const { agent } = useGateways();
  const client = useQueryClient();
  const key = detectedAgentsKey(agent.kind);

  useEffect(() => {
    const unsubscribe = agent.subscribeAgentsChanged(() => {
      void client.invalidateQueries({ queryKey: key });
    });
    return unsubscribe;
  }, [agent, client, key]);

  return useQuery({
    queryKey: key,
    queryFn: () => agent.detectInstalledAgents(),
  });
}

export function useRescanAgents() {
  const { agent } = useGateways();
  const client = useQueryClient();
  const key = detectedAgentsKey(agent.kind);

  return useMutation({
    mutationFn: () => agent.rescanInstalledAgents(),
    onSuccess: (snapshot) => {
      client.setQueryData(key, snapshot);
    },
  });
}
