import { useQueries } from "@tanstack/react-query";
import { useVirtualizer } from "@tanstack/react-virtual";
import { ChevronDown, ChevronRight, Plus, Search, SlidersHorizontal } from "lucide-react";
import { useCallback, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { useListedProjects } from "@/application/useCases/useListedProjects";
import type { BoardCard } from "@/domain/board/card";
import {
  cardMatchesWorkspaceFilter,
  DEFAULT_WORKSPACE_FILTER,
  workspaceFilterCount,
} from "@/domain/ide/workspaceCardFilter";
import { Input } from "@/presentation/components/ui/input";
import { WorkspaceCardRow } from "@/presentation/features/ide/WorkspaceCardRow";
import { WorkspaceFiltersPopover } from "@/presentation/features/ide/WorkspaceFiltersPopover";
import { WorkspaceUsageFooter } from "@/presentation/features/ide/WorkspaceUsageFooter";
import { useCliName } from "@/presentation/hooks/useCliName";
import { cn } from "@/presentation/lib/cn";
import { useIdeStore } from "@/stores/ideStore";
import { useUiStore } from "@/stores/uiStore";

type Row =
  | { kind: "project"; projectId: string; name: string; count: number; collapsed: boolean }
  | { kind: "card"; projectId: string; card: BoardCard };

export function WorkspaceSidebar({ testId = "workspace-sidebar" }: { testId?: string }) {
  const { t } = useTranslation();
  const { board, worktree } = useGateways();
  const projects = useListedProjects().data ?? [];
  const filter = useIdeStore((s) => s.filter);
  const setFilter = useIdeStore((s) => s.setFilter);
  const collapsed = useIdeStore((s) => s.collapsedProjectIds);
  const toggleProject = useIdeStore((s) => s.toggleProject);
  const selectedCardId = useIdeStore((s) => s.selectedCardId);
  const setSelectedCard = useIdeStore((s) => s.setSelectedCard);
  const openComposer = useIdeStore((s) => s.openComposer);
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);
  const cliName = useCliName();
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

  const { rows, shown, total, stageCounts, agents, mineCount } = useMemo(() => {
    const next: Row[] = [];
    let shownCount = 0;
    let totalCount = 0;
    const counts: Record<string, number> = {};
    const agentCounts = new Map<string, number>();
    let mine = 0;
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
        for (const card of visible) {
          next.push({ kind: "card", projectId: project.id, card });
        }
      }
    });
    return {
      rows: next,
      shown: shownCount,
      total: totalCount,
      stageCounts: counts,
      agents: [...agentCounts.entries()].map(([slug, count]) => ({
        slug,
        label: cliName(slug),
        count,
      })),
      mineCount: mine,
    };
  }, [agentOf, cliName, collapsed, filter, projections, projects]);

  const virtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement: () => parentRef.current,
    estimateSize: (index) => (rows[index]?.kind === "project" ? 28 : 72),
    overscan: 12,
  });

  const worktreeOf = (projectId: string, cardId: string) => {
    const index = projects.findIndex((project) => project.id === projectId);
    return worktrees[index]?.data?.find((own) => own.cardId === cardId);
  };

  const filterCount = workspaceFilterCount(filter);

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
        {filter.stages.length > 0 ||
        filter.agents.length > 0 ||
        filter.mine ||
        filter.unassigned ? (
          <div className="flex flex-wrap gap-1">
            {filter.stages.length > 0 ? (
              <button
                type="button"
                className="rounded-full border border-border-subtle bg-surface-elevated px-1.5 py-0.5 text-[10px] text-text-muted"
                onClick={() => setFilter({ ...filter, stages: [] })}
              >
                {t("ide.filters.stages", { count: filter.stages.length })}
              </button>
            ) : null}
            {filter.agents.length > 0 || filter.mine || filter.unassigned ? (
              <button
                type="button"
                className="rounded-full border border-border-subtle bg-surface-elevated px-1.5 py-0.5 text-[10px] text-text-muted"
                onClick={() => setFilter({ ...filter, agents: [], mine: false, unassigned: false })}
              >
                {[
                  filter.mine ? t("ide.filters.me") : null,
                  ...filter.agents.map((slug) => cliName(slug)),
                  filter.unassigned ? t("ide.filters.unassigned") : null,
                ]
                  .filter(Boolean)
                  .join(", ")}
              </button>
            ) : null}
            <span className="rounded-full border border-border-subtle bg-surface-elevated px-1.5 py-0.5 text-[10px] text-text-muted">
              {t(`ide.filters.sort.${filter.sort}`)}
            </span>
          </div>
        ) : null}
      </div>
      <div ref={parentRef} className="min-h-0 flex-1 overflow-auto px-1.5 py-2">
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
                    className="flex w-full items-center justify-between px-1.5 py-1 text-[11.5px] font-semibold"
                    onClick={() => toggleProject(row.projectId)}
                    data-testid={`workspace-project-${row.projectId}`}
                  >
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
                      {t("ide.sidebar.cards", { count: row.count })}
                    </span>
                  </button>
                ) : (
                  <WorkspaceCardRow
                    card={row.card}
                    worktree={worktreeOf(row.projectId, row.card.id)}
                    agentLabel={agentOf(row.card)}
                    selected={selectedCardId === row.card.id}
                    onSelect={() => {
                      setActiveProjectId(row.projectId);
                      setSelectedCard(row.projectId, row.card.id);
                    }}
                  />
                )}
              </div>
            );
          })}
        </div>
      </div>
      <WorkspaceUsageFooter />
    </aside>
  );
}
