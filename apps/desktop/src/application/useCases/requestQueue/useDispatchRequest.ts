import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { DispatchChoice, RequestWorkType } from "@/domain/requestQueue/queuedRequest";

/** Sends a request: it starts, or it waits when the plan is above 90%. */
export function useDispatchRequest() {
  const { requestQueue } = useGateways();
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: {
      projectId: string;
      workType: RequestWorkType;
      providerSlug: string;
      prompt: string;
      choice: DispatchChoice;
    }) =>
      requestQueue.dispatch(
        input.projectId,
        input.workType,
        input.providerSlug,
        input.prompt,
        input.choice,
      ),
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: ["request-queue"] });
      void client.invalidateQueries({ queryKey: ["agent-run", "working"] });
      void client.invalidateQueries({ queryKey: ["board"] });
    },
  });
}
