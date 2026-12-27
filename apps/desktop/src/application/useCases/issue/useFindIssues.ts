import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { issueQueryKeys } from "@/application/useCases/issue/issueQueryKeys";
import { useIssueSource } from "@/application/useCases/issue/useIssueSource";
import { FIRST_SEARCH } from "@/domain/issue/issueSearch";
import { canListIssues } from "@/domain/issue/issueSource";

/** A word this short finds everything, and the tracker takes its time. */
const SHORTEST = 2;

/** Issues by a part of the title or by the number, where the project has a tracker. */
export function useFindIssues(projectId: string, words: string | null) {
  const { issue } = useGateways();
  const source = useIssueSource(words === null ? null : projectId).data;
  const search = { ...FIRST_SEARCH, state: "any", text: words ?? "" };
  return useQuery({
    queryKey: issueQueryKeys.list(projectId, search),
    enabled: search.text.length >= SHORTEST && canListIssues(source),
    queryFn: () => issue.search(projectId, search),
    retry: false,
    staleTime: 60_000,
    placeholderData: keepPreviousData,
  });
}
