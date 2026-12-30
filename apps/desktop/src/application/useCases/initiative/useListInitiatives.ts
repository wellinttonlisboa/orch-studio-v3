import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Initiatives of this machine. Listing advances running waves. */
export function useListInitiatives(enabled = true) {
  const { initiative } = useGateways();
  return useQuery({
    queryKey: ["initiatives", initiative.kind],
    enabled,
    refetchInterval: 2000,
    queryFn: () => initiative.listInitiatives(),
  });
}
