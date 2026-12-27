import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export const terminalCommandQueryKey = ["system", "terminalCommand"] as const;

/** How the command stands. It asks the shell each time, since the person may have just changed it. */
export function useTerminalCommand() {
  const { system } = useGateways();
  return useQuery({
    queryKey: terminalCommandQueryKey,
    queryFn: () => system.getTerminalCommand(),
    staleTime: 0,
  });
}
