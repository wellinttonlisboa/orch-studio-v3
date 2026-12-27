import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { TERMINALS_KEY } from "@/application/useCases/terminal/useTerminals";
import type { Terminal } from "@/domain/terminal/terminal";

/** Closes a terminal, and stops what works in it. */
export function useCloseTerminal() {
  const { terminal } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (terminalId: string) => terminal.close(terminalId),
    onSuccess: (_, terminalId) => {
      client.setQueryData<Terminal[]>(TERMINALS_KEY, (all) =>
        all?.filter((own) => own.id !== terminalId),
      );
    },
  });
}
