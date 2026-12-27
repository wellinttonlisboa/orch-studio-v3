import { useInfiniteQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { mcpQueryKeys } from "@/application/useCases/mcp/mcpQueryKeys";
import { SHORTEST_REGISTRY_SEARCH } from "@/domain/mcp/mcpRegistry";

const FIVE_MINUTES = 5 * 60 * 1000;

/** Looks in the public registry, one page at a time. */
export function useMcpRegistry(search: string) {
  const { mcp } = useGateways();
  const text = search.trim();
  return useInfiniteQuery({
    queryKey: mcpQueryKeys.registry(text),
    queryFn: ({ pageParam }) => mcp.searchMcpRegistry(text, pageParam),
    initialPageParam: null as string | null,
    getNextPageParam: (page) => page.next,
    enabled: text.length >= SHORTEST_REGISTRY_SEARCH,
    staleTime: FIVE_MINUTES,
    retry: false,
  });
}
