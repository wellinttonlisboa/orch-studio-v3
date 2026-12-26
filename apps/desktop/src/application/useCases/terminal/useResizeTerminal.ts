import { useMutation } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useResizeTerminal() {
  const { terminal } = useGateways();
  return useMutation({
    mutationFn: (input: { sessionId: string; rows: number; cols: number }) =>
      terminal.resize(input.sessionId, input.rows, input.cols),
  });
}
