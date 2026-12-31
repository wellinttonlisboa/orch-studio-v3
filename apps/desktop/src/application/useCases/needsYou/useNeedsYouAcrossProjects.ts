import { useQueries } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { useFollowActivity } from "@/application/useCases/agentRun/useFollowActivity";
import { useListInteractiveApprovals } from "@/application/useCases/approvals/useListInteractiveApprovals";
import { doctorReportQueryKey } from "@/application/useCases/doctor/doctorReportQueryKey";
import { useProjects } from "@/application/useCases/useProjects";
import type { BoardProjection } from "@/domain/board/boardProjection";
import {
  collectNeedsYouAcrossProjects,
  type ProjectNeedsYouItem,
} from "@/domain/needsYou/collectNeedsYouAcrossProjects";

const ALL_CARDS = {};

export type NeedsYouAcrossProjects = {
  items: ProjectNeedsYouItem[];
  total: number;
  loading: boolean;
};

/** Needs you of every registered project, from the same five sources as the Inbox. */
export function useNeedsYouAcrossProjects(): NeedsYouAcrossProjects {
  const { doctor, board, flow, notifications, worktree } = useGateways();
  useFollowActivity(true);
  const projects = useProjects();
  const ids = (projects.data ?? []).map((own) => own.id);
  const doctors = useQueries({
    queries: ids.map((projectId) => ({
      queryKey: doctorReportQueryKey(projectId),
      queryFn: () => doctor.runDoctor(projectId),
    })),
  });
  const boards = useQueries({
    queries: ids.map((projectId) => ({
      queryKey: ["boardProjection", projectId, board.kind, ALL_CARDS],
      queryFn: () => board.getBoardProjection(projectId, ALL_CARDS),
      refetchInterval: ({ state }: { state: { data?: BoardProjection } }) => {
        const asks = state.data?.cards.some((card) => card.needsYouReason === "agent_request");
        return state.data?.agentWorkingCount || asks ? 3_000 : false;
      },
    })),
  });
  const approvals = useQueries({
    queries: ids.map((projectId) => ({
      queryKey: ["flow", "approvals", projectId, flow.kind],
      queryFn: () => flow.listApprovals(projectId),
    })),
  });
  const questions = useQueries({
    queries: ids.map((projectId) => ({
      queryKey: ["flow", "questions", projectId, flow.kind],
      queryFn: () => flow.listQuestions(projectId),
    })),
  });
  const attention = useQueries({
    queries: ids.map((projectId) => ({
      queryKey: ["project-attention", projectId, notifications.kind],
      queryFn: () => notifications.listProjectAttentionItems(projectId),
      refetchInterval: 30_000,
      refetchIntervalInBackground: true,
    })),
  });
  const permissions = useListInteractiveApprovals({
    status: "pending",
    enabled: ids.length > 0,
  });
  const worktreeAsks = useQueries({
    queries: ids.map((projectId) => ({
      queryKey: ["worktree", "removal-asks", projectId, worktree.kind],
      queryFn: () => worktree.listWorktreeRemovalAsks(projectId),
    })),
  });
  const loading =
    projects.isPending ||
    doctors.some((own) => own.isPending) ||
    boards.some((own) => own.isPending) ||
    approvals.some((own) => own.isPending) ||
    questions.some((own) => own.isPending) ||
    attention.some((own) => own.isPending) ||
    worktreeAsks.some((own) => own.isPending) ||
    (ids.length > 0 && permissions.isPending);
  const items = collectNeedsYouAcrossProjects(
    ids.map((projectId, index) => ({
      projectId,
      cards: boards[index]?.data?.cards ?? [],
      checks: doctors[index]?.data?.checks ?? [],
      approvals: approvals[index]?.data ?? [],
      questions: questions[index]?.data ?? [],
      attention: attention[index]?.data ?? [],
      permissions: (permissions.data ?? []).filter((own) => own.projectId === projectId),
      worktreeAsks: worktreeAsks[index]?.data ?? [],
    })),
  );
  return { items, total: items.length, loading };
}
