import { useState } from "react";
import { useRepairProject } from "@/application/useCases/doctor/useRepairProject";
import type { CheckRemedy } from "@/domain/doctor/checkRemedy";

type Running = { remedies: CheckRemedy[]; done: CheckRemedy[] };

export type HealthRepairs = {
  /** What is being solved, and what is solved already. Null when nothing is. */
  running: Running | null;
  run: (remedies: CheckRemedy[]) => void;
};

/** Solves what the app can, and follows how it goes. */
export function useHealthRepairs(projectId: string | null): HealthRepairs {
  const [running, setRunning] = useState<Running | null>(null);
  const { mutate } = useRepairProject();
  return {
    running,
    run: (remedies) => {
      if (projectId === null || running) {
        return;
      }
      setRunning({ remedies, done: [] });
      const onDone = (remedy: CheckRemedy) =>
        setRunning((own) => own && { ...own, done: [...own.done, remedy] });
      mutate({ projectId, remedies, onDone }, { onSettled: () => setRunning(null) });
    },
  };
}
