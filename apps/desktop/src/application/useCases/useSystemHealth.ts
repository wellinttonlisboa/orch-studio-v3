import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useSystemHealth(options?: { refetchInterval?: number }) {
  const { system } = useGateways();
  return useQuery({
    queryKey: ["system-health", system.kind],
    queryFn: () => system.getSystemHealth(),
    refetchInterval: options?.refetchInterval,
  });
}
