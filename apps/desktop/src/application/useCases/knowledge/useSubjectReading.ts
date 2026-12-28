import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { knowledgeQueryKeys } from "@/application/useCases/knowledge/knowledgeQueryKeys";
import { isGoingOn } from "@/domain/knowledge/subjectReading";

const SOON_MS = 1_500;

/** How the reading of subjects goes in a project or, with null, in general. */
export function useSubjectReading(projectId: string | null) {
  const { knowledge } = useGateways();
  return useQuery({
    queryKey: [...knowledgeQueryKeys.reading, projectId, knowledge.kind],
    queryFn: () => knowledge.subjectReading(projectId),
    refetchInterval: ({ state: { data } }) => (data && isGoingOn(data) ? SOON_MS : false),
  });
}

/** Brings or deletes the model of this computer, or lets the reading go on after a failure. */
export function useChangeSubjectReading() {
  const { knowledge } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (change: "fetchModel" | "removeModel" | "readAgain") => knowledge[change](),
    onSettled: () => queryClient.invalidateQueries({ queryKey: knowledgeQueryKeys.reading }),
  });
}
