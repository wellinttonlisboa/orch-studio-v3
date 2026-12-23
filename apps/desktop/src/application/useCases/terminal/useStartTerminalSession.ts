import { useMutation } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { StartTerminalSessionInput } from "@/application/ports/terminalGateway";

export function useStartTerminalSession() {
  const { terminal } = useGateways();
  return useMutation({
    mutationFn: (input: StartTerminalSessionInput) => terminal.startSession(input),
  });
}
