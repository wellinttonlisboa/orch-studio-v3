import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { mcpQueryKeys } from "@/application/useCases/mcp/mcpQueryKeys";

/** Recommended servers; they only change with the app itself. */
export function useMcpCatalog() {
  const { mcp } = useGateways();
  return useQuery({
    queryKey: mcpQueryKeys.catalog,
    queryFn: () => mcp.listMcpCatalog(),
    staleTime: Number.POSITIVE_INFINITY,
  });
}
