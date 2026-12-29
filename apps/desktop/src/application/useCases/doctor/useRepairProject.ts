import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { doctorReportQueryKey } from "@/application/useCases/doctor/doctorReportQueryKey";
import { settingsQueryKeys } from "@/application/useCases/settings/settingsQueryKeys";
import type { CheckRemedy } from "@/domain/doctor/checkRemedy";

type Repairs = {
  projectId: string;
  remedies: CheckRemedy[];
  /** Hears of each one that is done. */
  onDone: (remedy: CheckRemedy) => void;
};

/** Solves problems one after the other, and checks the project at the end. */
export function useRepairProject() {
  const { doctor } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: async ({ projectId, remedies, onDone }: Repairs) => {
      for (const remedy of remedies) {
        await doctor.repairProject(projectId, remedy);
        onDone(remedy);
      }
    },
    onSettled: () =>
      Promise.all([
        client.invalidateQueries({ queryKey: doctorReportQueryKey() }),
        client.invalidateQueries({ queryKey: ["projects"] }),
        client.invalidateQueries({ queryKey: settingsQueryKeys.git }),
      ]),
  });
}
