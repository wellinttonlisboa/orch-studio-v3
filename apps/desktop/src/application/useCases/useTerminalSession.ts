import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { StartTerminalSessionInput } from "@/application/ports/terminalGateway";

export function useStartTerminalSession() {
  const { terminal } = useGateways();
  return useMutation({
    mutationFn: (input: StartTerminalSessionInput) => terminal.startSession(input),
  });
}

export function useWriteTerminalInput() {
  const { terminal } = useGateways();
  return useMutation({
    mutationFn: (input: { sessionId: string; data: string }) =>
      terminal.writeInput(input.sessionId, input.data),
  });
}

export function useResizeTerminal() {
  const { terminal } = useGateways();
  return useMutation({
    mutationFn: (input: { sessionId: string; rows: number; cols: number }) =>
      terminal.resize(input.sessionId, input.rows, input.cols),
  });
}

export function useStopTerminalSession() {
  const { terminal } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (sessionId: string) => terminal.stop(sessionId),
    onSettled: async () => {
      await queryClient.invalidateQueries({ queryKey: ["terminal"] });
    },
  });
}
