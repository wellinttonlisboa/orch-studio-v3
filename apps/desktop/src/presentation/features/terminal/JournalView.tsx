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
import { useListAgentProfiles } from "@/application/useCases/agentProfile/useListAgentProfiles";
import { useBoard } from "@/application/useCases/board/useBoard";
import { useJournalEntries } from "@/application/useCases/journal/useJournalEntries";
import { useJournalTelemetrySummary } from "@/application/useCases/providerUsage/useJournalTelemetrySummary";
import { useUpdateUsagePrivacySettings } from "@/application/useCases/providerUsage/useUpdateUsagePrivacySettings";
import { useUsagePrivacySettings } from "@/application/useCases/providerUsage/useUsagePrivacySettings";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { useProjects } from "@/application/useCases/useProjects";
import { CARD_WORK_STAGES } from "@/domain/board/cardStage";
import type { JournalEntry } from "@/domain/journal/journalEntry";
import type { JournalTelemetryBucket } from "@/domain/providerUsage/journalTelemetryBucket";
import { ActiveCliSelector } from "@/presentation/components/common/ActiveCliSelector";
import { EntityPicker, type EntityPickerItem } from "@/presentation/components/common/EntityPicker";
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
import { Switch } from "@/presentation/components/ui/switch";
import {
  JOURNAL_ACTOR_KINDS,
  JOURNAL_SORT_OPTIONS,
  JOURNAL_SOURCES,
  JOURNAL_STATUSES,
  journalActorKindLabelKey,
  journalActorLabel,
  journalScopeLabelKey,
  journalSortLabelKey,
  journalSourceLabelKey,
  journalStatusLabelKey,
} from "@/presentation/features/terminal/journalI18n";
import { activityTextLabel } from "@/presentation/lib/activityTextLabel";
import { agentProfileName } from "@/presentation/lib/agentProfileTexts";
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

function formatTelemetryBucket(bucket: JournalTelemetryBucket, t: TFunction): string {
  const tokens = bucket.totalInputTokens + bucket.totalOutputTokens;
  const successPct = (bucket.successRateBasisPoints / 100).toFixed(1);
  const costUsd = (bucket.totalCostUsdMicros / 1_000_000).toFixed(2);
  return t("journal.telemetry.bucketSummary", {
    runs: bucket.runCount,
    success: successPct,
    durationMs: bucket.totalDurationMs,
    tokens,
    cost: costUsd,
  });
}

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
  const [agentProfileId, setAgentProfileId] = useState<string | null>(null);
  const [stageFilter, setStageFilter] = useState<string | null>(null);

  const boardProjectId = projectIds.length === 1 ? projectIds[0] : null;
  const boardQuery = useBoard(boardProjectId);

  const listQuery = useJournalEntries({
    search: search.trim() || null,
    projectIds,
    cardIds,
    actorKind,
    sources: sourceFilter ? [sourceFilter] : [],
    cliProvider,
    agentProfileId,
    stage: stageFilter,
    window: "30d",
    sort,
    limit: 500,
  });
  const profilesQuery = useListAgentProfiles();
  const privacyQuery = useUsagePrivacySettings();
  const updatePrivacy = useUpdateUsagePrivacySettings();
  const telemetry = useJournalTelemetrySummary({
    window: "30d",
    projectId: boardProjectId,
    agentProfileId,
    stage: stageFilter,
  });

  const projectItems: EntityPickerItem[] = useMemo(
    () =>
      (projectsQuery.data ?? []).map((project) => ({
        id: project.id,
        label: project.displayName,
        subtitle: project.path,
      })),
    [projectsQuery.data],
  );

  const cardItems: EntityPickerItem[] = useMemo(() => {
    if (boardQuery.data?.cards?.length) {
      return boardQuery.data.cards.map((card) => ({
        id: card.id,
        label: card.title,
        subtitle: t(`cardStage.${card.stage}`),
      }));
    }
    const fromRows = new Map<string, EntityPickerItem>();
    for (const row of listQuery.data ?? []) {
      if (row.cardId) {
        fromRows.set(row.cardId, { id: row.cardId, label: row.cardId });
      }
    }
    return [...fromRows.values()];
  }, [boardQuery.data, listQuery.data, t]);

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
    if (agentProfileId) count += 1;
    if (stageFilter) count += 1;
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
    agentProfileId,
    stageFilter,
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
    setAgentProfileId(null);
    setStageFilter(null);
  };

  const profileItems: EntityPickerItem[] = useMemo(
    () =>
      (profilesQuery.data ?? []).map((profile) => ({
        id: profile.id,
        label: agentProfileName(profile, t),
        subtitle: profile.slug,
      })),
    [profilesQuery.data, t],
  );

  const stageItems: EntityPickerItem[] = useMemo(
    () =>
      CARD_WORK_STAGES.map((step) => ({
        id: step,
        label: t(`cardStage.${step}`),
      })),
    [t],
  );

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
          cell: (info) => (
            <span className="line-clamp-1 font-medium">
              {activityTextLabel(info.getValue(), t)}
            </span>
          ),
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
                {entry.cliProvider ?? t("terminal.workspace.cliShell")} ·{" "}
                {journalActorLabel(entry.actorName, t)}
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
              <EntityPicker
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
              <EntityPicker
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

            <ActiveCliSelector
              value={cliProvider}
              onValueChange={setCliProvider}
              agents={agentsQuery.data?.agents ?? []}
              label={t("terminal.journal.filterCli")}
            />

            <div className="space-y-1">
              <Label className="text-xs text-muted-foreground">
                {t("journal.telemetry.filterAgentProfile")}
              </Label>
              <EntityPicker
                mode="single"
                items={profileItems}
                value={agentProfileId}
                onValueChange={setAgentProfileId}
                placeholder={t("terminal.journal.filterAny")}
                searchPlaceholder={t("journal.telemetry.filterAgentProfileSearch")}
                emptyLabel={t("journal.telemetry.filterAgentProfileEmpty")}
                data-testid="journal-filter-agent-profile"
              />
            </div>

            <div className="space-y-1">
              <Label className="text-xs text-muted-foreground">
                {t("journal.telemetry.filterStage")}
              </Label>
              <EntityPicker
                mode="single"
                items={stageItems}
                value={stageFilter}
                onValueChange={setStageFilter}
                placeholder={t("terminal.journal.filterAny")}
                searchPlaceholder={t("journal.telemetry.filterStageSearch")}
                emptyLabel={t("journal.telemetry.filterStageEmpty")}
                data-testid="journal-filter-stage"
              />
            </div>

            {privacyQuery.data ? (
              <div className="flex items-center justify-between gap-2 rounded-md border border-border px-2 py-2">
                <Label className="text-xs">{t("journal.telemetry.redactSecrets")}</Label>
                <Switch
                  data-testid="journal-redact-vault-secrets"
                  checked={privacyQuery.data.redactVaultSecrets}
                  disabled={updatePrivacy.isPending}
                  onCheckedChange={(checked: boolean) =>
                    updatePrivacy.mutate({
                      ...privacyQuery.data,
                      redactVaultSecrets: checked,
                    })
                  }
                />
              </div>
            ) : null}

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
        {telemetry.data && telemetry.data.byAgentProfile.length > 0 ? (
          <div className="border-b border-border px-3 py-2" data-testid="journal-telemetry-summary">
            <p className="mb-2 text-xs font-medium text-muted-foreground">
              {t("journal.telemetry.byAgentRole")}
            </p>
            <div className="flex flex-wrap gap-2">
              {telemetry.data.byAgentProfile.map((bucket) => (
                <div
                  key={bucket.key}
                  className="min-w-[12rem] rounded-md border border-border/80 bg-muted/20 px-2 py-1.5 text-xs"
                >
                  <p className="font-medium">{bucket.key || t("journal.telemetry.unknownRole")}</p>
                  <p className="text-muted-foreground">{formatTelemetryBucket(bucket, t)}</p>
                </div>
              ))}
            </div>
          </div>
        ) : null}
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
