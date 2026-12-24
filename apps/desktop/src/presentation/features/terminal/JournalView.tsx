import { flexRender } from "@tanstack/react-table";
import {
  getCoreRowModel,
  type LegacyColumnDef,
  legacyCreateColumnHelper,
  useLegacyTable,
} from "@tanstack/react-table/legacy";
import { useVirtualizer } from "@tanstack/react-virtual";
import type { TFunction } from "i18next";
import { PanelLeftCloseIcon, PanelLeftOpenIcon } from "lucide-react";
import { useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useBoard } from "@/application/useCases/board/useBoard";
import { useJournalEntries } from "@/application/useCases/journal/useJournalEntries";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { useProjects } from "@/application/useCases/useProjects";
import type { JournalEntry } from "@/domain/journal/journalEntry";
import { OrchActiveCliSelector } from "@/presentation/components/orch/OrchActiveCliSelector";
import {
  OrchEntityPicker,
  type OrchEntityPickerItem,
} from "@/presentation/components/orch/OrchEntityPicker";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";
import {
  JOURNAL_ACTOR_KINDS,
  JOURNAL_SORT_OPTIONS,
  JOURNAL_SOURCES,
  JOURNAL_STATUSES,
  journalActorKindLabelKey,
  journalScopeLabelKey,
  journalSortLabelKey,
  journalSourceLabelKey,
  journalStatusLabelKey,
} from "@/presentation/features/terminal/journalI18n";
import { cn } from "@/presentation/lib/cn";

const FILTER_NONE = "__none__";
const TABLE_GRID =
  "grid-cols-[minmax(0,8rem)_minmax(0,1.4fr)_minmax(0,1fr)_minmax(0,1fr)_minmax(0,7rem)_auto]";

type JournalViewProps = {
  defaultProjectId: string | null;
  selectedEntryId: string | null;
  onSelectEntry: (entryId: string) => void;
};

const columnHelper = legacyCreateColumnHelper<JournalEntry>();

function formatTelemetry(entry: JournalEntry, t: TFunction) {
  const parts: string[] = [];
  if (entry.durationMs != null) {
    parts.push(t("terminal.journal.durationMs", { ms: entry.durationMs }));
  }
  if (entry.costUsd != null) {
    parts.push(t("terminal.journal.costUsdShort", { usd: entry.costUsd.toFixed(2) }));
  }
  const tokens = (entry.inputTokens ?? 0) + (entry.outputTokens ?? 0);
  if (entry.inputTokens != null || entry.outputTokens != null) {
    parts.push(t("terminal.journal.tokenTotal", { count: tokens }));
  }
  return parts.length > 0 ? parts.join(" · ") : t("terminal.journal.telemetryEmpty");
}

export function JournalView({
  defaultProjectId,
  selectedEntryId,
  onSelectEntry,
}: JournalViewProps) {
  const { t } = useTranslation();
  const projectsQuery = useProjects();
  const agentsQuery = useDetectedAgents();

  const [railOpen, setRailOpen] = useState(true);
  const [search, setSearch] = useState("");
  const [projectIds, setProjectIds] = useState<string[]>(
    defaultProjectId ? [defaultProjectId] : [],
  );
  const [cardIds, setCardIds] = useState<string[]>([]);
  const [cliProvider, setCliProvider] = useState<string | null>(null);
  const [actorKind, setActorKind] = useState<string | null>(null);
  const [sourceFilter, setSourceFilter] = useState<string | null>(null);
  const [statusFilter, setStatusFilter] = useState<string | null>(null);
  const [sort, setSort] = useState<string>("recent");

  const boardProjectId = projectIds.length === 1 ? projectIds[0] : null;
  const boardQuery = useBoard(boardProjectId);

  const listQuery = useJournalEntries({
    search: search.trim() || null,
    projectIds,
    cardIds,
    actorKind,
    sources: sourceFilter ? [sourceFilter] : [],
    cliProvider,
    sort,
    limit: 500,
  });

  const projectItems: OrchEntityPickerItem[] = useMemo(
    () =>
      (projectsQuery.data ?? []).map((project) => ({
        id: project.id,
        label: project.displayName,
        subtitle: project.path,
      })),
    [projectsQuery.data],
  );

  const cardItems: OrchEntityPickerItem[] = useMemo(() => {
    if (boardQuery.data?.cards?.length) {
      return boardQuery.data.cards.map((card) => ({
        id: card.id,
        label: card.title,
        subtitle: card.status,
      }));
    }
    const fromRows = new Map<string, OrchEntityPickerItem>();
    for (const row of listQuery.data ?? []) {
      if (row.cardId) {
        fromRows.set(row.cardId, { id: row.cardId, label: row.cardId });
      }
    }
    return [...fromRows.values()];
  }, [boardQuery.data, listQuery.data]);

  const rows = useMemo(() => {
    const raw = listQuery.data ?? [];
    if (!statusFilter) {
      return raw;
    }
    return raw.filter((entry) => entry.status === statusFilter);
  }, [listQuery.data, statusFilter]);

  const activeFilterCount = useMemo(() => {
    let count = 0;
    if (search.trim()) count += 1;
    if (projectIds.length) count += 1;
    if (cardIds.length) count += 1;
    if (cliProvider) count += 1;
    if (actorKind) count += 1;
    if (sourceFilter) count += 1;
    if (statusFilter) count += 1;
    if (sort !== "recent") count += 1;
    return count;
  }, [
    actorKind,
    cardIds.length,
    cliProvider,
    projectIds.length,
    search,
    sort,
    sourceFilter,
    statusFilter,
  ]);

  const clearFilters = () => {
    setSearch("");
    setProjectIds(defaultProjectId ? [defaultProjectId] : []);
    setCardIds([]);
    setCliProvider(null);
    setActorKind(null);
    setSourceFilter(null);
    setStatusFilter(null);
    setSort("recent");
  };

  const columns = useMemo(
    () =>
      [
        columnHelper.accessor("createdAtUnixMs", {
          header: () => t("terminal.journal.colTime"),
          cell: (info) => (
            <span className="font-mono text-xs text-muted-foreground">
              {new Date(info.getValue()).toLocaleString()}
            </span>
          ),
        }),
        columnHelper.accessor("commandOrTitle", {
          header: () => t("terminal.journal.colCommand"),
          cell: (info) => <span className="line-clamp-1 font-medium">{info.getValue()}</span>,
        }),
        columnHelper.display({
          id: "context",
          header: () => t("terminal.journal.colContext"),
          cell: ({ row }) => {
            const entry = row.original;
            const bits = [
              entry.projectId ? entry.projectId : null,
              entry.cardId ? entry.cardId : null,
              entry.scope ? t(journalScopeLabelKey(entry.scope)) : null,
            ].filter(Boolean);
            return (
              <span className="line-clamp-1 text-xs text-muted-foreground">
                {bits.length ? bits.join(" · ") : t("terminal.journal.contextNone")}
              </span>
            );
          },
        }),
        columnHelper.display({
          id: "cliActor",
          header: () => t("terminal.journal.colCliActor"),
          cell: ({ row }) => {
            const entry = row.original;
            return (
              <span className="line-clamp-1 text-xs">
                {entry.cliProvider ?? t("terminal.workspace.cliShell")} · {entry.actorName}
              </span>
            );
          },
        }),
        columnHelper.display({
          id: "telemetry",
          header: () => t("terminal.journal.colTelemetry"),
          cell: ({ row }) => (
            <span className="line-clamp-1 font-mono text-[11px] text-muted-foreground">
              {formatTelemetry(row.original, t)}
            </span>
          ),
        }),
        columnHelper.accessor("status", {
          header: () => t("terminal.journal.colStatus"),
          cell: (info) => (
            <Badge variant="outline" className="font-normal">
              {t(journalStatusLabelKey(info.getValue()))}
            </Badge>
          ),
        }),
      ] as LegacyColumnDef<JournalEntry>[],
    [t],
  );

  const table = useLegacyTable({
    data: rows,
    columns,
    getCoreRowModel: getCoreRowModel(),
  });

  const parentRef = useRef<HTMLDivElement | null>(null);
  const tableRows = table.getRowModel().rows;
  const virtualizer = useVirtualizer({
    count: tableRows.length,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 44,
    overscan: 10,
  });

  const headerGroup = table.getHeaderGroups()[0];

  return (
    <div className="flex h-full min-h-0" data-testid="journal-view">
      <aside
        className={cn(
          "flex shrink-0 flex-col border-r border-border bg-surface-1 transition-[width] duration-200",
          railOpen ? "w-[236px]" : "w-10",
        )}
        data-testid="journal-filter-rail"
      >
        <div className="flex items-center justify-between border-b border-border px-2 py-2">
          {railOpen ? (
            <span className="text-xs font-semibold">{t("terminal.journal.filtersTitle")}</span>
          ) : null}
          <Button
            type="button"
            variant="ghost"
            size="icon"
            className="size-8"
            onClick={() => setRailOpen((open) => !open)}
            aria-label={
              railOpen ? t("terminal.journal.collapseFilters") : t("terminal.journal.expandFilters")
            }
          >
            {railOpen ? (
              <PanelLeftCloseIcon className="size-4" />
            ) : (
              <PanelLeftOpenIcon className="size-4" />
            )}
          </Button>
        </div>
        {railOpen ? (
          <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-3">
            <div className="space-y-1">
              <Label className="text-xs text-muted-foreground">
                {t("terminal.journal.searchLabel")}
              </Label>
              <Input
                value={search}
                onChange={(event) => setSearch(event.target.value)}
                placeholder={t("terminal.journal.searchPlaceholder")}
                className="h-8"
                data-testid="journal-search"
              />
            </div>

            <div className="space-y-1">
              <Label className="text-xs text-muted-foreground">
                {t("terminal.workspace.entityProject")}
              </Label>
              <OrchEntityPicker
                mode="multiple"
                items={projectItems}
                value={projectIds}
                onValueChange={setProjectIds}
                placeholder={t("terminal.journal.filterProjectsPlaceholder")}
                searchPlaceholder={t("terminal.journal.filterProjectsSearch")}
                emptyLabel={t("terminal.journal.filterProjectsEmpty")}
                data-testid="journal-filter-projects"
              />
            </div>

            <div className="space-y-1">
              <Label className="text-xs text-muted-foreground">
                {t("terminal.workspace.entityCard")}
              </Label>
              <OrchEntityPicker
                mode="multiple"
                items={cardItems}
                value={cardIds}
                onValueChange={setCardIds}
                placeholder={t("terminal.journal.filterCardsPlaceholder")}
                searchPlaceholder={t("terminal.journal.filterCardsSearch")}
                emptyLabel={t("terminal.journal.filterCardsEmpty")}
                disabled={cardItems.length === 0}
                data-testid="journal-filter-cards"
              />
            </div>

            <OrchActiveCliSelector
              value={cliProvider}
              onValueChange={setCliProvider}
              agents={agentsQuery.data?.agents ?? []}
              label={t("terminal.journal.filterCli")}
            />

            <div className="space-y-1">
              <Label className="text-xs text-muted-foreground">
                {t("terminal.journal.filterActorKind")}
              </Label>
              <Select
                value={actorKind ?? FILTER_NONE}
                onValueChange={(value) => setActorKind(value === FILTER_NONE ? null : value)}
              >
                <SelectTrigger className="h-8">
                  <SelectValue placeholder={t("terminal.journal.filterAny")} />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={FILTER_NONE}>{t("terminal.journal.filterAny")}</SelectItem>
                  {JOURNAL_ACTOR_KINDS.map((kind) => (
                    <SelectItem key={kind} value={kind}>
                      {t(journalActorKindLabelKey(kind))}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>

            <div className="space-y-1">
              <Label className="text-xs text-muted-foreground">
                {t("terminal.journal.filterSource")}
              </Label>
              <Select
                value={sourceFilter ?? FILTER_NONE}
                onValueChange={(value) => setSourceFilter(value === FILTER_NONE ? null : value)}
              >
                <SelectTrigger className="h-8">
                  <SelectValue placeholder={t("terminal.journal.filterAny")} />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={FILTER_NONE}>{t("terminal.journal.filterAny")}</SelectItem>
                  {JOURNAL_SOURCES.map((source) => (
                    <SelectItem key={source} value={source}>
                      {t(journalSourceLabelKey(source))}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>

            <div className="space-y-1">
              <Label className="text-xs text-muted-foreground">
                {t("terminal.journal.filterStatus")}
              </Label>
              <Select
                value={statusFilter ?? FILTER_NONE}
                onValueChange={(value) => setStatusFilter(value === FILTER_NONE ? null : value)}
              >
                <SelectTrigger className="h-8">
                  <SelectValue placeholder={t("terminal.journal.filterAny")} />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={FILTER_NONE}>{t("terminal.journal.filterAny")}</SelectItem>
                  {JOURNAL_STATUSES.map((status) => (
                    <SelectItem key={status} value={status}>
                      {t(journalStatusLabelKey(status))}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>

            <div className="space-y-1">
              <Label className="text-xs text-muted-foreground">
                {t("terminal.journal.filterSort")}
              </Label>
              <Select value={sort} onValueChange={setSort}>
                <SelectTrigger className="h-8">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {JOURNAL_SORT_OPTIONS.map((option) => (
                    <SelectItem key={option} value={option}>
                      {t(journalSortLabelKey(option))}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>

            <Button
              type="button"
              variant="outline"
              size="sm"
              className="mt-auto"
              onClick={clearFilters}
              disabled={activeFilterCount === 0}
            >
              {t("terminal.journal.clearFilters")}
              {activeFilterCount > 0 ? (
                <Badge variant="secondary" className="ml-2 font-normal">
                  {activeFilterCount}
                </Badge>
              ) : null}
            </Button>
          </div>
        ) : null}
      </aside>

      <section className="flex min-h-0 min-w-0 flex-1 flex-col">
        <div
          className={cn(
            "grid border-b border-border px-3 py-2 text-xs font-medium text-muted-foreground",
            TABLE_GRID,
          )}
        >
          {headerGroup?.headers.map((header) => (
            <div key={header.id}>
              {header.isPlaceholder
                ? null
                : flexRender(header.column.columnDef.header, header.getContext())}
            </div>
          )) ?? null}
        </div>
        <div ref={parentRef} className="min-h-0 flex-1 overflow-auto">
          <div className="relative w-full" style={{ height: `${virtualizer.getTotalSize()}px` }}>
            {virtualizer.getVirtualItems().map((virtualRow) => {
              const row = tableRows[virtualRow.index];
              if (!row) {
                return null;
              }
              const entry = row.original;
              const selected = selectedEntryId === entry.id;
              return (
                <button
                  key={row.id}
                  type="button"
                  data-index={virtualRow.index}
                  ref={virtualizer.measureElement}
                  className={cn(
                    "absolute left-0 grid w-full items-center gap-2 border-b border-border/60 px-3 py-2 text-left text-sm hover:bg-muted/40",
                    TABLE_GRID,
                    selected && "bg-muted/60",
                  )}
                  style={{ transform: `translateY(${virtualRow.start}px)` }}
                  onClick={() => onSelectEntry(entry.id)}
                  data-testid="journal-row"
                >
                  {row.getVisibleCells().map((cell) => (
                    <span key={cell.id} className="min-w-0 truncate">
                      {flexRender(cell.column.columnDef.cell, cell.getContext())}
                    </span>
                  ))}
                </button>
              );
            })}
          </div>
          {!listQuery.isLoading && rows.length === 0 ? (
            <p className="p-4 text-sm text-muted-foreground">{t("terminal.journal.empty")}</p>
          ) : null}
        </div>
      </section>
    </div>
  );
}
