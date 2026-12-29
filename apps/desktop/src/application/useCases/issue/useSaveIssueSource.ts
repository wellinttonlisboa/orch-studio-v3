import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { issueQueryKeys } from "@/application/useCases/issue/issueQueryKeys";
import type { IssueSourceChoice } from "@/domain/issue/issueSource";

const NONE: IssueSourceChoice = { address: "", project: null, cardLabels: {} };

/** Changes one thing of what is on file, so two changes in a row do not undo each other. */
export function useSaveIssueSource(projectId: string) {
  const { issue } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    scope: { id: "issue-source" },
    mutationFn: async (change: Partial<IssueSourceChoice>) =>
      issue.saveSource(projectId, {
        ...((await issue.getSource(projectId)) ?? NONE),
        ...change,
      }),
    onSuccess: (source) => {
      queryClient.setQueryData(issueQueryKeys.source(projectId), source);
      return queryClient.invalidateQueries({ queryKey: issueQueryKeys.project(projectId) });
    },
  });
}
