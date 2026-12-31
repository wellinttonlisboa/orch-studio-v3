import { useQueries } from "@tanstack/react-query";
import { useNavigate } from "@tanstack/react-router";
import { useVirtualizer } from "@tanstack/react-virtual";
import {
  ChevronDown,
  ChevronRight,
  FolderGit2,
  Plus,
  Search,
  SearchX,
  SlidersHorizontal,
  X,
} from "lucide-react";
import { useCallback, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { useListedProjects } from "@/application/useCases/useListedProjects";
import type { BoardCard } from "@/domain/board/card";
import { shortCliName } from "@/domain/ide/shortCliName";
import {
  cardMatchesWorkspaceFilter,
  DEFAULT_WORKSPACE_FILTER,
  workspaceFilterCount,
} from "@/domain/ide/workspaceCardFilter";
import { Input } from "@/presentation/components/ui/input";
import { IdeEmptyState } from "@/presentation/features/ide/IdeEmptyState";
import { WorkspaceCardRow } from "@/presentation/features/ide/WorkspaceCardRow";
import { WorkspaceFiltersPopover } from "@/presentation/features/ide/WorkspaceFiltersPopover";
import { WorkspaceUsageFooter } from "@/presentation/features/ide/WorkspaceUsageFooter";
import { useCliName } from "@/presentation/hooks/useCliName";
import { cn } from "@/presentation/lib/cn";
import { useIdeStore } from "@/stores/ideStore";
import { useUiStore } from "@/stores/uiStore";

const CARD_PREVIEW = 3;

type Row =
  | {
      kind: "project";
      projectId: string;
      name: string;
      count: number;
      total: number;
      collapsed: boolean;
      running: number;
      needsYou: number;
      readOnly: boolean;
    }
  | { kind: "card"; projectId: string; card: BoardCard }
  | { kind: "more"; projectId: string; hidden: number; shown: number; total: number };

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
  const openComposer = useIdeStore((s) => s.openComposer);
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);
  const cliName = useCliName();
  const detected = useDetectedAgents().data?.agents.filter((agent) => agent.installed) ?? [];
  const navigate = useNavigate();
  const [filtersOpen, setFiltersOpen] = useState(false);
  const [expandedProjects, setExpandedProjects] = useState<string[]>([]);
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
  const additionalRoots = useQueries({
    queries: projects.map((project) => ({
      queryKey: ["worktree", "additionalRoots", project.id, worktree.kind],
      queryFn: () => worktree.listAdditionalRoots(project.id),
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
    const readOnlyPaths = new Set(
      additionalRoots.flatMap((query) =>
        (query.data ?? []).filter((root) => root.readOnly).map((root) => root.path),
      ),
    );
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
      const running = cards.filter((card) => card.boardColumn === "working").length;
      const needsYou = cards.filter((card) => card.needsYouReason).length;
      next.push({
        kind: "project",
        projectId: project.id,
        name: project.displayName,
        count: visible.length,
        total: cards.length,
        collapsed: isCollapsed,
        running,
        needsYou,
        readOnly: readOnlyPaths.has(project.path),
      });
      if (!isCollapsed) {
        const preview = expandedProjects.includes(project.id)
          ? visible
          : visible.slice(0, CARD_PREVIEW);
        for (const card of preview) {
          next.push({ kind: "card", projectId: project.id, card });
        }
        if (visible.length > preview.length) {
          next.push({
            kind: "more",
            projectId: project.id,
            hidden: visible.length - preview.length,
            shown: preview.length,
            total: visible.length,
          });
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
  }, [
    additionalRoots,
    agentOf,
    cliName,
    collapsed,
    detected,
    expandedProjects,
    filter,
    projections,
    projects,
  ]);

  const virtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement: () => parentRef.current,
    estimateSize: (index) =>
      rows[index]?.kind === "card" ? 72 : rows[index]?.kind === "project" ? 44 : 28,
    overscan: 12,
  });

  const worktreeOf = (projectId: string, cardId: string) => {
    const index = projects.findIndex((project) => project.id === projectId);
    return worktrees[index]?.data?.find((own) => own.cardId === cardId);
  };

  const filterCount = workspaceFilterCount(filter);
  const loading =
    listed.isPending ||
    projections.some((query) => query.isPending) ||
    (projects.length > 0 &&
      projections.some((query) => query.data === undefined && !query.isError));

  return (
    <aside className="flex h-full min-h-0 flex-col bg-surface-canvas" data-testid={testId}>
      <div className="flex h-[34px] items-center justify-between border-b border-border-hairline px-2.5 text-[11px] font-semibold tracking-wide text-text-muted uppercase">
        <span>{t("ide.sidebar.title")}</span>
        <button
          type="button"
          aria-label={t("ide.sidebar.newCard")}
          data-testid="workspace-new-card"
          onClick={() => openComposer("card")}
        >
          <Plus className="size-3.5" aria-hidden />
        </button>
      </div>
      <div className="flex flex-col gap-1.5 border-b border-border-hairline p-2">
        <div className="flex items-center gap-1.5">
          <div className="flex h-7 min-w-0 flex-1 items-center gap-1.5 rounded-md border border-border-subtle bg-surface-elevated px-2 text-[11.5px] text-text-muted">
            <Search className="size-3.5" aria-hidden />
            <Input
              value={filter.query}
              onChange={(event) => setFilter({ ...filter, query: event.target.value })}
              placeholder={t("ide.sidebar.search")}
              aria-label={t("ide.sidebar.search")}
              className="h-6 border-0 bg-transparent p-0 shadow-none"
            />
          </div>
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
              <button
                type="button"
                aria-label={t("ide.sidebar.filters")}
                data-testid="workspace-filters-open"
                className={cn(
                  "relative grid size-7 place-items-center rounded-md border border-border-subtle bg-surface-elevated text-text-muted",
                  filterCount > 0 && "border-accent-brand/40 bg-accent-muted text-accent-brand",
                )}
              >
                <SlidersHorizontal className="size-3.5" aria-hidden />
                {filterCount > 0 ? (
                  <span className="absolute -top-1 -right-1 grid size-3.5 place-items-center rounded-full bg-accent-brand text-[8.5px] font-bold text-accent-brand-foreground">
                    {filterCount}
                  </span>
                ) : null}
              </button>
            }
          />
        </div>
        <div className="flex items-center justify-between gap-1">
          {(
            [
              ["active", "ide.sidebar.active"],
              ["mine", "ide.sidebar.mine"],
              ["needsYou", "ide.sidebar.needsYou"],
              ["all", "ide.sidebar.all"],
            ] as const
          ).map(([id, key]) => (
            <button
              key={id}
              type="button"
              className={cn(
                "h-[22px] rounded-[5px] px-1.5 text-[10.5px] font-medium text-text-muted",
                filter.quick === id &&
                  "border border-accent-brand/40 bg-accent-muted font-semibold text-accent-brand",
              )}
              onClick={() => setFilter({ ...filter, quick: id })}
            >
              {t(key)}
            </button>
          ))}
        </div>
        {filter.stages.length > 0 ||
        filter.agents.length > 0 ||
        filter.mine ||
        filter.unassigned ? (
          <div className="flex flex-wrap gap-1">
            {filter.stages.length > 0 ? (
              <button
                type="button"
                aria-label={t("ide.filters.remove", {
                  label: t("ide.filters.stages", { count: filter.stages.length }),
                })}
                className="inline-flex items-center gap-1 rounded-full border border-border-subtle bg-surface-elevated px-1.5 py-0.5 text-[10px] text-text-muted"
                onClick={() => setFilter({ ...filter, stages: [] })}
              >
                {t("ide.filters.stages", { count: filter.stages.length })}
                <X className="size-2.5" aria-hidden />
              </button>
            ) : null}
            {filter.agents.length > 0 || filter.mine || filter.unassigned ? (
              <button
                type="button"
                aria-label={t("ide.filters.remove", {
                  label: [
                    filter.mine ? t("ide.filters.me") : null,
                    ...filter.agents.map((slug) => shortCliName(slug, cliName(slug))),
                    filter.unassigned ? t("ide.filters.unassigned") : null,
                  ]
                    .filter(Boolean)
                    .join(", "),
                })}
                className="inline-flex items-center gap-1 rounded-full border border-border-subtle bg-surface-elevated px-1.5 py-0.5 text-[10px] text-text-muted"
                onClick={() => setFilter({ ...filter, agents: [], mine: false, unassigned: false })}
              >
                {[
                  filter.mine ? t("ide.filters.me") : null,
                  ...filter.agents.map((slug) => shortCliName(slug, cliName(slug))),
                  filter.unassigned ? t("ide.filters.unassigned") : null,
                ]
                  .filter(Boolean)
                  .join(", ")}
                <X className="size-2.5" aria-hidden />
              </button>
            ) : null}
            <span className="rounded-full border border-border-subtle bg-surface-elevated px-1.5 py-0.5 text-[10px] text-text-muted">
              {t(`ide.filters.sort.${filter.sort}`)}
            </span>
          </div>
        ) : null}
        <p className="text-[10px] text-text-muted">
          <span>{t("ide.sidebar.showing", { shown, total })}</span>
          <span> · </span>
          <button
            type="button"
            className="font-medium text-accent-brand"
            onClick={() => setFilter(DEFAULT_WORKSPACE_FILTER)}
          >
            {t("ide.sidebar.clear")}
          </button>
        </p>
      </div>
      <div ref={parentRef} className="min-h-0 flex-1 overflow-auto px-1.5 py-2">
        {loading ? (
          <p className="px-2 py-3 text-[11px] text-text-muted">{t("state.loading")}</p>
        ) : total === 0 ? (
          <IdeEmptyState
            testId="workspace-sidebar-empty"
            icon={FolderGit2}
            title={t("ide.sidebar.emptyTitle")}
            description={t("ide.sidebar.empty")}
          />
        ) : shown === 0 ? (
          <IdeEmptyState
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
                      className="flex w-full flex-col px-1.5 py-1 text-left text-[11.5px] font-semibold"
                      onClick={() => toggleProject(row.projectId)}
                      data-testid={`workspace-project-${row.projectId}`}
                    >
                      <span className="flex w-full items-center justify-between">
                        <span className="flex min-w-0 items-center gap-1.5">
                          {row.collapsed ? (
                            <ChevronRight className="size-3 text-text-muted" aria-hidden />
                          ) : (
                            <ChevronDown className="size-3 text-text-muted" aria-hidden />
                          )}
                          <span className="grid size-4 place-items-center rounded bg-accent-brand text-[9px] font-bold text-accent-brand-foreground">
                            {row.name.slice(0, 2).toUpperCase()}
                          </span>
                          <span className="truncate">{row.name}</span>
                        </span>
                        <span className="font-mono text-[10px] font-normal text-text-muted">
                          {row.readOnly
                            ? t("ide.sidebar.readOnly")
                            : t("ide.sidebar.cards", { count: row.total })}
                        </span>
                      </span>
                      {row.collapsed ? (
                        <span className="pl-6 text-[10px] font-normal text-text-muted">
                          {row.readOnly
                            ? t("ide.sidebar.readOnlyMount")
                            : t("ide.sidebar.projectSummary", {
                                cards: t("ide.sidebar.cards", { count: row.total }),
                                running: t("ide.sidebar.running", { count: row.running }),
                                needs: t("ide.sidebar.needsYouSummary", { count: row.needsYou }),
                              })}
                        </span>
                      ) : null}
                    </button>
                  ) : row.kind === "more" ? (
                    <button
                      type="button"
                      className="flex w-full items-center justify-between px-2 py-1 text-[11px] text-accent-brand"
                      onClick={() =>
                        setExpandedProjects((current) =>
                          current.includes(row.projectId) ? current : [...current, row.projectId],
                        )
                      }
                    >
                      <span>{t("ide.sidebar.showMore", { count: row.hidden })}</span>
                      <span className="text-text-muted">
                        {t("ide.sidebar.shownOf", { shown: row.shown, total: row.total })}
                      </span>
                    </button>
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
      <WorkspaceUsageFooter />
    </aside>
  );
}
