import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { knowledgeQueryKeys } from "@/application/useCases/knowledge/knowledgeQueryKeys";

/** Changes what is on file, so two changes in a row do not undo each other. */
export function useSaveDocumentSources(projectId: string) {
  const { knowledge } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    scope: { id: "knowledge-documents" },
    mutationFn: async (change: (paths: string[]) => string[]) => {
      const { sources } = await knowledge.documentSources(projectId);
      return knowledge.saveDocumentSources(projectId, change(sources.map((own) => own.path)));
    },
    onSettled: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: knowledgeQueryKeys.documents(projectId) }),
        queryClient.invalidateQueries({ queryKey: knowledgeQueryKeys.searches(projectId) }),
      ]),
  });
}
