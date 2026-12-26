import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useGetTerminalSession(sessionId: string | null) {
  const { terminal } = useGateways();
  return useQuery({
    queryKey: ["terminal-session", terminal.kind, sessionId],
    enabled: Boolean(sessionId),
    queryFn: () => terminal.getSession(sessionId as string),
  });
}
