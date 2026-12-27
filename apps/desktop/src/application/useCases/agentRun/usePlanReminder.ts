import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Whether the person waits for the plan that stopped a run, and how to change that. */
export function usePlanReminder(projectId: string, runId: string) {
  const { agentRun } = useGateways();
  const queryClient = useQueryClient();
  const queryKey = ["agent-run", "plan-reminders", projectId];
  const reminders = useQuery({
    queryKey,
    queryFn: () => agentRun.listPlanReminders(projectId),
  });
  const change = useMutation({
    meta: { announceFailure: true },
    mutationFn: (wanted: boolean) => agentRun.changePlanReminder(projectId, runId, wanted),
    onSuccess: () => queryClient.invalidateQueries({ queryKey }),
  });
  return {
    wanted: reminders.data?.includes(runId) ?? false,
    changing: change.isPending,
    change: change.mutate,
  };
}
