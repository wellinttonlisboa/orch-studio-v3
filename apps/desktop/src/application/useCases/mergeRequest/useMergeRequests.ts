import { keepPreviousData, useInfiniteQuery } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { useGateways } from "@/application/gateways";
import { mergeRequestQueryKeys } from "@/application/useCases/mergeRequest/mergeRequestQueryKeys";
import type { MergeRequestPage } from "@/domain/mergeRequest/mergeRequest";
import type { MergeRequestSearch } from "@/domain/mergeRequest/mergeRequestSearch";

/** Merge requests of a project. The last list that was read stays while another one comes, or fails. */
export function useMergeRequests(projectId: string, search: MergeRequestSearch) {
  const { mergeRequest } = useGateways();
  const query = useInfiniteQuery({
    queryKey: mergeRequestQueryKeys.list(projectId, search),
    queryFn: ({ pageParam }) => mergeRequest.search(projectId, search, pageParam),
    initialPageParam: null as string | null,
    getNextPageParam: (last) => last.next,
    // The server already took its time to answer, and a refusal stays the same.
    retry: false,
    staleTime: 60_000,
    placeholderData: keepPreviousData,
  });
  const [last, setLast] = useState<{ pages: MergeRequestPage[]; readAt: number } | null>(null);
  const { data, dataUpdatedAt, isPlaceholderData } = query;
  useEffect(() => {
    if (data && !isPlaceholderData) {
      setLast({ pages: data.pages, readAt: dataUpdatedAt });
    }
  }, [data, dataUpdatedAt, isPlaceholderData]);
  const pages = data?.pages ?? last?.pages;
  return {
    /** Null while nothing was read. */
    found: pages ? pages.flatMap((own) => own.mergeRequests) : null,
    counts: pages?.at(-1)?.counts ?? null,
    /** When the list on the screen was read. */
    readAt: last?.readAt ?? null,
    error: query.error,
    isPending: query.isPending,
    isFetching: query.isFetching,
    refetch: query.refetch,
    more: query.hasNextPage ? { read: query.fetchNextPage, busy: query.isFetchingNextPage } : null,
  };
}
