import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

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
