import type { QueryClient, QueryKey } from "@tanstack/react-query";

/**
 * Reloads matching queries after a write.
 *
 * TanStack Query reuses an in-flight first load when `invalidateQueries` runs
 * before that query has data. Cancelling the load first makes the next fetch
 * see the write.
 */
export async function refreshQueries(queryClient: QueryClient, queryKey: QueryKey): Promise<void> {
  await queryClient.cancelQueries({ queryKey });
  await queryClient.invalidateQueries({ queryKey });
}
