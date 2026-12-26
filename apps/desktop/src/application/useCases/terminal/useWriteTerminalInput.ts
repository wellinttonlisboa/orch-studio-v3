import { useMutation } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useWriteTerminalInput() {
  const { terminal } = useGateways();
  return useMutation({
    mutationFn: (input: { sessionId: string; data: string }) =>
      terminal.writeInput(input.sessionId, input.data),
  });
}
