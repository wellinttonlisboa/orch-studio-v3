import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Tells whether the sessions of the CLIs may be read. A no erases what was read. */
export function useAnswerCliHistory() {
  const { usage } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (allowed: boolean) => usage.answerCliHistory(allowed),
    onSettled: () => queryClient.invalidateQueries({ queryKey: ["usage", "report"] }),
  });
}
