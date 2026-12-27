import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { issueQueryKeys } from "@/application/useCases/issue/issueQueryKeys";

type IssueKey = {
  /** The address that the person saw. */
  address: string;
  /** With null, the key of the address before. */
  key: string | null;
};

/** Tries a key in the tracker and keeps it in the vault. */
export function useSaveIssueKey(projectId: string) {
  const { issue } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: ({ address, key }: IssueKey) => issue.saveKey(projectId, address, key),
    // Also when it fails: the address may be another one by now.
    onSettled: () => queryClient.invalidateQueries({ queryKey: issueQueryKeys.project(projectId) }),
  });
}
