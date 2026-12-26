import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useFlowSummary(projectId: string | null) {
  const { flow } = useGateways();
  const approvals = useQuery({
    queryKey: ["flow", "approvals", projectId, flow.kind],
    enabled: Boolean(projectId),
    queryFn: () => flow.listApprovals(projectId as string),
  });
  const questions = useQuery({
    queryKey: ["flow", "questions", projectId, flow.kind],
    enabled: Boolean(projectId),
    queryFn: () => flow.listQuestions(projectId as string),
  });
  const pendingApprovals =
    approvals.data?.filter((a) => a.required && a.status === "pending").length ?? 0;
  const blockingQuestions =
    questions.data?.filter((q) => q.blocking && q.status === "open").length ?? 0;
  return { pendingApprovals, blockingQuestions, approvals, questions };
}
