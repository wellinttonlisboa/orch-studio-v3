import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { TERMINALS_KEY } from "@/application/useCases/terminal/useTerminals";

const CONTROL_C = "\u0003";

/** Asks the program of a terminal to stop, as Ctrl+C does. The terminal stays. */
export function useStopProgram() {
  const { terminal } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (terminalId: string) => terminal.write(terminalId, CONTROL_C),
    onSuccess: () => client.invalidateQueries({ queryKey: TERMINALS_KEY }),
  });
}
