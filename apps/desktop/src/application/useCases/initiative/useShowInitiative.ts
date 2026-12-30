import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** One initiative. Showing advances running waves. */
export function useShowInitiative(id: string | null) {
  const { initiative } = useGateways();
  return useQuery({
    queryKey: ["initiatives", initiative.kind, id],
    enabled: Boolean(id),
    refetchInterval: 2000,
    queryFn: () => initiative.showInitiative(id ?? ""),
  });
}
