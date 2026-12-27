import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { useGateways } from "@/application/gateways";
import { issueQueryKeys } from "@/application/useCases/issue/issueQueryKeys";
import type { IssuePage } from "@/domain/issue/issue";
import type { IssueSearch } from "@/domain/issue/issueSearch";

/** Issues of a project. The last list that was read stays while another one comes, or fails. */
export function useIssues(projectId: string, search: IssueSearch) {
  const { issue } = useGateways();
  const query = useQuery({
    queryKey: issueQueryKeys.list(projectId, search),
    queryFn: () => issue.search(projectId, search),
    // The tracker already took its time to answer, and a refusal stays the same.
    retry: false,
    staleTime: 60_000,
    placeholderData: keepPreviousData,
  });
  const [last, setLast] = useState<{ page: IssuePage; readAt: number } | null>(null);
  const { data, dataUpdatedAt, isPlaceholderData } = query;
  useEffect(() => {
    if (data && !isPlaceholderData) {
      setLast({ page: data, readAt: dataUpdatedAt });
    }
  }, [data, dataUpdatedAt, isPlaceholderData]);
  return {
    found: data ?? last?.page ?? null,
    /** When the list on the screen was read. */
    readAt: last?.readAt ?? null,
    error: query.error,
    isFetching: query.isFetching,
    isPending: query.isPending,
    refetch: query.refetch,
  };
}
