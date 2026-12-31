import { useFollowActivity } from "@/application/useCases/agentRun/useFollowActivity";
import { useListInteractiveApprovals } from "@/application/useCases/approvals/useListInteractiveApprovals";
import { useBoardProjection } from "@/application/useCases/board/useBoardProjection";
import { useDoctorReport } from "@/application/useCases/doctor/useDoctorReport";
import { useFlowSummary } from "@/application/useCases/flow/useFlowSummary";
import { useProjectAttentionItems } from "@/application/useCases/notifications/useProjectAttentionItems";
import { useWorktreeRemovalAsks } from "@/application/useCases/worktree/useWorktreeRemovalAsks";
import { collectNeedsYouItems } from "@/domain/needsYou/collectNeedsYouItems";
import type { NeedsYouDestination } from "@/domain/needsYou/needsYouDestination";
import type { NeedsYouItem } from "@/domain/needsYou/needsYouItem";
import { resolveNeedsYouDestination } from "@/domain/needsYou/resolveNeedsYouDestination";

const ALL_CARDS = {};

export type NeedsYouSnapshot = {
  items: NeedsYouItem[];
  destination: NeedsYouDestination;
  loading: boolean;
  total: number;
};

/** The waiting items of the project, and where Needs you should go. */
export function useNeedsYouSnapshot(projectId: string | null): NeedsYouSnapshot {
  useFollowActivity(Boolean(projectId));
  const board = useBoardProjection(projectId, ALL_CARDS);
  const doctor = useDoctorReport(projectId);
  const flow = useFlowSummary(projectId);
  const attention = useProjectAttentionItems(projectId);
  const permissions = useListInteractiveApprovals({
    projectId,
    status: "pending",
    enabled: Boolean(projectId),
  });
  const worktreeAsks = useWorktreeRemovalAsks(projectId);

  const loading =
    Boolean(projectId) &&
    (board.isPending ||
      doctor.isPending ||
      flow.approvals.isPending ||
      flow.questions.isPending ||
      attention.isPending ||
      permissions.isPending ||
      worktreeAsks.isPending);

  const items = collectNeedsYouItems({
    cards: board.data?.cards ?? [],
    checks: doctor.data?.checks ?? [],
    approvals: flow.approvals.data ?? [],
    questions: flow.questions.data ?? [],
    attention: attention.data ?? [],
    permissions: permissions.data ?? [],
    worktreeAsks: worktreeAsks.data ?? [],
  });

  return {
    items,
    destination: resolveNeedsYouDestination(items, loading),
    loading,
    total: items.length,
  };
}
