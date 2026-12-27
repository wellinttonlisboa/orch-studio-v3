import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { terminalCommandQueryKey } from "@/application/useCases/system/useTerminalCommand";

type Change = { install: string } | "remove";

/** Installs the command by a name, or removes it. */
export function useChangeTerminalCommand() {
  const { system } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (change: Change) =>
      change === "remove"
        ? system.removeTerminalCommand()
        : system.installTerminalCommand(change.install),
    meta: { announceFailure: true },
    onSuccess: (command) => queryClient.setQueryData(terminalCommandQueryKey, command),
    onError: () => queryClient.invalidateQueries({ queryKey: terminalCommandQueryKey }),
  });
}
