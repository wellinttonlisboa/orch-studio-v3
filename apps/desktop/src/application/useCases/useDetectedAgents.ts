import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useDetectedAgents() {
  const { agent } = useGateways();
  return useQuery({
    queryKey: ["agents-detected", agent.kind],
    queryFn: () => agent.detectInstalledAgents(),
  });
}
