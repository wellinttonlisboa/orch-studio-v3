import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { mergeRequestQueryKeys } from "@/application/useCases/mergeRequest/mergeRequestQueryKeys";

type HostKey = {
  /** The address that the person saw. */
  address: string;
  key: string;
};

/** Tries a key in the server and keeps it in the vault. */
export function useSaveHostKey(projectId: string) {
  const { mergeRequest } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: ({ address, key }: HostKey) => mergeRequest.saveKey(projectId, address, key),
    // Also when it fails: the address may be another one by now.
    onSettled: () =>
      queryClient.invalidateQueries({ queryKey: mergeRequestQueryKeys.project(projectId) }),
  });
}
