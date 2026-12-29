import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { doctorReportQueryKey } from "@/application/useCases/doctor/doctorReportQueryKey";

/** Checks again, and looks for the agents of this computer. */
export function useCheckAgain(projectId: string | null) {
  const { doctor } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: () => doctor.checkAgain(projectId),
    onSuccess: (report) => {
      client.setQueryData(doctorReportQueryKey(projectId), report);
      return Promise.all([
        client.invalidateQueries({ queryKey: ["projects"] }),
        client.invalidateQueries({ queryKey: ["agents-detected"] }),
      ]);
    },
  });
}
