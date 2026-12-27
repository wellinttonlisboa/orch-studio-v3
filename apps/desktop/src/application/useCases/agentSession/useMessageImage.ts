import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** A picture that came with a message. It never changes. */
export function useMessageImage(projectId: string, sessionId: string, imageId: string) {
  const { agentSession } = useGateways();
  return useQuery({
    queryKey: ["message-image", projectId, sessionId, imageId],
    queryFn: () => agentSession.readImage(projectId, sessionId, imageId),
    staleTime: Number.POSITIVE_INFINITY,
    retry: false,
  });
}
