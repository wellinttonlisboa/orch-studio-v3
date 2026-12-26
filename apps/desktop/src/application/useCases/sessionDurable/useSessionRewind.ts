import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { sessionDurableQueryKeys } from "@/application/useCases/sessionDurable/sessionDurableQueryKeys";
import type { RewindMode } from "@/domain/sessionDurable/sessionDurable";

export function usePreviewSessionRewind(sessionId: string | null) {
  const { sessionDurable } = useGateways();
  return useMutation({
    mutationFn: (checkpointId: string) =>
      sessionDurable.previewRewind(sessionId as string, checkpointId),
  });
}

export function useExecuteSessionRewind(sessionId: string | null) {
  const { sessionDurable, agentSession } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({
      checkpointId,
      mode,
      projectId,
    }: {
      checkpointId: string;
      mode: RewindMode;
      projectId: string;
    }) =>
      sessionDurable.executeRewind(sessionId as string, checkpointId, mode).then(() => ({
        projectId,
      })),
    onSuccess: ({ projectId }) => {
      void queryClient.invalidateQueries({
        queryKey: sessionDurableQueryKeys.checkpoints(sessionId, sessionDurable.kind),
      });
      if (projectId && sessionId) {
        void queryClient.invalidateQueries({
          queryKey: ["agent-sessions", projectId, agentSession.kind],
        });
        void queryClient.invalidateQueries({
          queryKey: ["agent-session", projectId, sessionId, agentSession.kind],
        });
      }
    },
  });
}
