import type { BoardCard } from "@/domain/board/card";
export type WorkspaceStageFilter =
  | "specify"
  | "plan"
  | "tasks"
  | "implement"
  | "review"
  | "release"
  | "homolog"
  | "production"
  | "done";

export type WorkspaceQuickFilter = "active" | "mine" | "needsYou" | "all";
export type WorkspaceSort = "recent" | "stage" | "name";

export type WorkspaceCardFilter = {
  query: string;
  quick: WorkspaceQuickFilter;
  stages: WorkspaceStageFilter[];
  agents: string[];
  mine: boolean;
  unassigned: boolean;
  hideDone: boolean;
  sort: WorkspaceSort;
};

export const DEFAULT_WORKSPACE_FILTER: WorkspaceCardFilter = {
  query: "",
  quick: "active",
  stages: [],
  agents: [],
  mine: false,
  unassigned: false,
  hideDone: true,
  sort: "recent",
};

export function workspaceFilterCount(filter: WorkspaceCardFilter): number {
  return (
    filter.stages.length +
    filter.agents.length +
    (filter.mine ? 1 : 0) +
    (filter.unassigned ? 1 : 0) +
    (filter.hideDone ? 0 : 1)
  );
}

export function cardMatchesWorkspaceFilter(
  card: BoardCard,
  filter: WorkspaceCardFilter,
  agentOf: (card: BoardCard) => string | null,
): boolean {
  const hay = `${card.humanId ?? ""} ${card.id} ${card.title} ${agentOf(card) ?? ""}`.toLowerCase();
  if (filter.query.trim() && !hay.includes(filter.query.trim().toLowerCase())) {
    return false;
  }
  if (filter.hideDone && card.stage === "done") {
    return false;
  }
  if (filter.quick === "needsYou" && !card.needsYouReason) {
    return false;
  }
  if (filter.quick === "mine" && !card.ownerHandle && !agentOf(card)) {
    return false;
  }
  if (filter.quick === "active" && card.stage === "done") {
    return false;
  }
  if (filter.stages.length > 0) {
    const stage =
      card.stage === "release" && card.boardColumn === "homolog" ? "homolog" : card.stage;
    if (!filter.stages.includes(stage as WorkspaceStageFilter)) {
      return false;
    }
  }
  const agent = card.agentProfileSlug;
  if (filter.mine && !card.ownerHandle) {
    return false;
  }
  if (filter.unassigned && (card.ownerHandle || agent)) {
    return false;
  }
  if (filter.agents.length > 0 && (!agent || !filter.agents.includes(agent))) {
    return false;
  }
  return true;
}
