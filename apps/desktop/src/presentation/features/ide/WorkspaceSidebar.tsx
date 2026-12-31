import { useQueries } from "@tanstack/react-query";
import { useNavigate } from "@tanstack/react-router";
import { useVirtualizer } from "@tanstack/react-virtual";
import {
  ChevronDown,
  ChevronRight,
  FolderGit2,
  ListFilter,
  Plus,
  Search,
  SearchX,
  SquarePen,
} from "lucide-react";
import { useCallback, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { useListedProjects } from "@/application/useCases/useListedProjects";
import type { BoardCard } from "@/domain/board/card";
import { shortCliName } from "@/domain/ide/shortCliName";
import { cardMatchesWorkspaceFilter } from "@/domain/ide/workspaceCardFilter";
import { IconButton } from "@/presentation/components/common/IconButton";
import { SectionHeader } from "@/presentation/components/common/SectionHeader";
import { ShellEmptyState } from "@/presentation/components/common/ShellEmptyState";
import { Input } from "@/presentation/components/ui/input";
import { WorkspaceCardRow } from "@/presentation/features/ide/WorkspaceCardRow";
import { WorkspaceFiltersPopover } from "@/presentation/features/ide/WorkspaceFiltersPopover";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useIdeStore } from "@/stores/ideStore";
import { useShellNavStore } from "@/stores/shellNavStore";
import { useUiStore } from "@/stores/uiStore";

type Row =
  | {
      kind: "project";
      projectId: string;
      name: string;
      count: number;
      collapsed: boolean;
    }
  | { kind: "worktree"; projectId: string; label: string; meta: string }
  | { kind: "card"; projectId: string; card: BoardCard };

export function WorkspaceSidebar({ testId = "workspace-sidebar" }: { testId?: string }) {
  const { t } = useTranslation();
  const { board, worktree } = useGateways();
  const listed = useListedProjects();
  const projects = listed.data ?? [];
  const filter = useIdeStore((s) => s.filter);
  const setFilter = useIdeStore((s) => s.setFilter);
  const collapsed = useIdeStore((s) => s.collapsedProjectIds);
  const toggleProject = useIdeStore((s) => s.toggleProject);
  const selectedCardId = useIdeStore((s) => s.selectedCardId);
  const setSelectedCard = useIdeStore((s) => s.setSelectedCard);
  const setStackedOrigin = useShellNavStore((s) => s.setStackedOrigin);
  const openComposer = useIdeStore((s) => s.openComposer);
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);
  const cliName = useCliName();
  const detected = useDetectedAgents().data?.agents.filter((agent) => agent.installed) ?? [];
  const navigate = useNavigate();
  const [filtersOpen, setFiltersOpen] = useState(false);
  const parentRef = useRef<HTMLDivElement>(null);

  const projections = useQueries({
    queries: projects.map((project) => ({
      queryKey: ["boardProjection", project.id, board.kind, {}],
      queryFn: () => board.getBoardProjection(project.id, {}),
    })),
  });
  const worktrees = useQueries({
    queries: projects.map((project) => ({
      queryKey: ["worktree", "statuses", project.id, worktree.kind],
      queryFn: () => worktree.listCardWorktreeStatuses(project.id),
    })),
  });

  const agentOf = useCallback(
    (card: BoardCard) => (card.agentProfileSlug ? cliName(card.agentProfileSlug) : null),
    [cliName],
  );

  const { rows, shown, total, stageCounts, agents, mineCount, unassignedCount } = useMemo(() => {
    const next: Row[] = [];
    let shownCount = 0;
    let totalCount = 0;
    const counts: Record<string, number> = {};
    const agentCounts = new Map<string, number>();
    let mine = 0;
    let unassigned = 0;
    projects.forEach((project, index) => {
      const cards = projections[index]?.data?.cards ?? [];
      totalCount += cards.length;
      for (const card of cards) {
        counts[card.stage] = (counts[card.stage] ?? 0) + 1;
        if (card.ownerHandle) {
          mine += 1;
        }
        if (card.agentProfileSlug) {
          agentCounts.set(card.agentProfileSlug, (agentCounts.get(card.agentProfileSlug) ?? 0) + 1);
        }
        if (!card.ownerHandle && !card.agentProfileSlug) {
          unassigned += 1;
        }
      }
      const visible = cards.filter((card) => cardMatchesWorkspaceFilter(card, filter, agentOf));
      shownCount += visible.length;
      const isCollapsed = collapsed.includes(project.id);
      next.push({
        kind: "project",
        projectId: project.id,
        name: project.displayName,
        count: visible.length,
        collapsed: isCollapsed,
      });
      if (!isCollapsed) {
        next.push({
          kind: "worktree",
          projectId: project.id,
          label: t("ide.sidebar.mainBranch"),
          meta: t("ide.sidebar.clean"),
        });
        for (const card of visible) {
          next.push({ kind: "card", projectId: project.id, card });
        }
      }
    });
    const agentRows = new Map(agentCounts);
    for (const agent of detected) {
      if (!agentRows.has(agent.kind)) {
        agentRows.set(agent.kind, 0);
      }
    }
    return {
      rows: next,
      shown: shownCount,
      total: totalCount,
      stageCounts: counts,
      agents: [...agentRows.entries()].map(([slug, count]) => ({
        slug,
        label: cliName(slug),
        count,
      })),
      mineCount: mine,
      unassignedCount: unassigned,
    };
  }, [agentOf, cliName, collapsed, detected, filter, projections, projects, t]);

  const virtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement: () => parentRef.current,
    estimateSize: (index) => (rows[index]?.kind === "project" ? 28 : 30),
    overscan: 12,
  });

  const worktreeOf = (projectId: string, cardId: string) => {
    const index = projects.findIndex((project) => project.id === projectId);
    return worktrees[index]?.data?.find((own) => own.cardId === cardId);
  };

  const loading =
    listed.isPending ||
    projections.some((query) => query.isPending) ||
    (projects.length > 0 &&
      projections.some((query) => query.data === undefined && !query.isError));

  return (
    <aside
      className="flex h-full min-h-0 w-sidebar shrink-0 flex-col bg-surface-frame px-2 pt-1.5 pb-2"
      data-testid={testId}
    >
      <div className="mb-2.5 flex items-center gap-1">
        <div className="flex h-8 min-w-0 flex-1 items-center gap-2 rounded-md bg-frame-hover px-2.5 text-[13px] text-text-muted">
          <Search className="size-3.5" strokeWidth={1.75} aria-hidden />
          <Input
            value={filter.query}
            onChange={(event) => setFilter({ ...filter, query: event.target.value })}
            placeholder={t("ide.sidebar.search")}
            aria-label={t("ide.sidebar.search")}
            className="h-7 border-0 bg-transparent p-0 shadow-none"
          />
        </div>
        <IconButton
          icon={SquarePen}
          label={t("ide.sidebar.compose")}
          data-testid="workspace-compose"
          className="size-[30px]"
          onClick={() => openComposer("chat")}
        />
      </div>
      <SectionHeader
        title={t("ide.sidebar.title")}
        actions={
          <>
            <WorkspaceFiltersPopover
              open={filtersOpen}
              onOpenChange={setFiltersOpen}
              filter={filter}
              onChange={setFilter}
              stageCounts={stageCounts}
              agents={agents}
              mineCount={mineCount}
              unassignedCount={unassignedCount}
              matching={shown}
              trigger={
                <IconButton
                  icon={ListFilter}
                  label={t("ide.sidebar.filters")}
                  data-testid="workspace-filters-open"
                />
              }
            />
            <IconButton
              icon={Plus}
              label={t("ide.sidebar.newCard")}
              data-testid="workspace-new-card"
              onClick={() => openComposer("card")}
            />
          </>
        }
      />
      <div ref={parentRef} className="min-h-0 flex-1 overflow-auto">
        {loading ? (
          <p className="px-2 py-3 text-[12px] text-text-muted">{t("state.loading")}</p>
        ) : total === 0 ? (
          <ShellEmptyState
            testId="workspace-sidebar-empty"
            icon={FolderGit2}
            title={t("ide.sidebar.emptyTitle")}
            description={t("ide.sidebar.empty")}
          />
        ) : shown === 0 ? (
          <ShellEmptyState
            testId="workspace-sidebar-no-matches"
            icon={SearchX}
            title={t("ide.sidebar.noMatchesTitle")}
            description={t("ide.sidebar.noMatches")}
          />
        ) : (
          <div style={{ height: virtualizer.getTotalSize(), position: "relative" }}>
            {virtualizer.getVirtualItems().map((item) => {
              const row = rows[item.index];
              if (!row) {
                return null;
              }
              return (
                <div
                  key={item.key}
                  className="absolute top-0 left-0 w-full"
                  style={{ transform: `translateY(${item.start}px)` }}
                >
                  {row.kind === "project" ? (
                    <button
                      type="button"
                      className="flex h-7 w-full items-center gap-1.5 rounded-md px-1.5 text-left text-[13px] font-semibold text-text-primary"
                      onClick={() => toggleProject(row.projectId)}
                      data-testid={`workspace-project-${row.projectId}`}
                    >
                      {row.collapsed ? (
                        <ChevronRight className="size-3 text-text-muted" aria-hidden />
                      ) : (
                        <ChevronDown className="size-3 text-text-muted" aria-hidden />
                      )}
                      <span className="grid size-4 place-items-center rounded bg-text-muted text-[9px] font-bold text-surface-canvas">
                        {row.name.slice(0, 2).toUpperCase()}
                      </span>
                      <span className="min-w-0 flex-1 truncate">{row.name}</span>
                      <span className="text-[11px] font-medium text-text-faint">{row.count}</span>
                    </button>
                  ) : row.kind === "worktree" ? (
                    <div className="flex h-[30px] items-center gap-1.5 pr-2 pl-6 text-[13px] text-text-muted">
                      <span className="size-1.5 rounded-full bg-text-faint" />
                      <span className="min-w-0 flex-1 truncate">{row.label}</span>
                      <span className="font-mono text-[11px] text-text-faint">{row.meta}</span>
                    </div>
                  ) : (
                    <WorkspaceCardRow
                      card={row.card}
                      worktree={worktreeOf(row.projectId, row.card.id)}
                      agentLabel={
                        row.card.agentProfileSlug
                          ? shortCliName(
                              row.card.agentProfileSlug,
                              cliName(row.card.agentProfileSlug),
                            )
                          : null
                      }
                      selected={selectedCardId === row.card.id}
                      onSelect={() => {
                        setActiveProjectId(row.projectId);
                        setSelectedCard(row.projectId, row.card.id);
                        setStackedOrigin("/workspaces");
                        void navigate({
                          to: "/board/$cardId",
                          params: { cardId: row.card.id },
                          search: { view: "chat" },
                        });
                      }}
                    />
                  )}
                </div>
              );
            })}
          </div>
        )}
      </div>
    </aside>
  );
}
