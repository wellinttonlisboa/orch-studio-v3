import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useListTerminalSessions() {
  const { terminal } = useGateways();
  return useQuery({
    queryKey: ["terminal-sessions", terminal.kind],
    queryFn: () => terminal.listSessions(),
    refetchInterval: 5_000,
  });
}
