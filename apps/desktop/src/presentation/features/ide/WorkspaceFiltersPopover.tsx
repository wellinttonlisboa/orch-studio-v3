import { useVirtualizer } from "@tanstack/react-virtual";
import { Check } from "lucide-react";
import { type ReactNode, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { CARD_WORK_STAGES } from "@/domain/board/cardStage";
import type { WorkspaceCardFilter, WorkspaceSort } from "@/domain/ide/workspaceCardFilter";
import { workspaceFilterCount } from "@/domain/ide/workspaceCardFilter";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import {
  Command,
  CommandEmpty,
  CommandInput,
  CommandList,
} from "@/presentation/components/ui/command";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
import { Switch } from "@/presentation/components/ui/switch";
import { cn } from "@/presentation/lib/cn";

const STAGES = [...CARD_WORK_STAGES, "homolog", "production", "done"] as const;
const SORTS: WorkspaceSort[] = ["recent", "stage", "name"];

const STAGE_TILE: Record<(typeof STAGES)[number], string> = {
  specify: "bg-accent-muted text-accent-brand",
  plan: "bg-accent-muted text-accent-brand",
  tasks: "bg-accent-muted text-accent-brand",
  implement: "bg-accent-muted text-accent-brand",
  review: "bg-accent-muted text-accent-brand",
  release: "bg-surface-canvas text-text-muted",
  homolog: "bg-status-amber/15 text-status-amber",
  production: "bg-status-amber/15 text-status-amber",
  done: "bg-status-emerald/15 text-status-emerald",
};

type FilterRow =
  | { kind: "mine"; id: "me" }
  | { kind: "agent"; id: string }
  | { kind: "unassigned"; id: "unassigned" };

type WorkspaceFiltersPopoverProps = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  filter: WorkspaceCardFilter;
  onChange: (filter: WorkspaceCardFilter) => void;
  stageCounts: Record<string, number>;
  agents: { slug: string; label: string; count: number }[];
  mineCount: number;
  matching: number;
  trigger: ReactNode;
};

export function WorkspaceFiltersPopover({
  open,
  onOpenChange,
  filter,
  onChange,
  stageCounts,
  agents,
  mineCount,
  matching,
  trigger,
}: WorkspaceFiltersPopoverProps) {
  const { t } = useTranslation();
  const parentRef = useRef<HTMLDivElement>(null);
  const [query, setQuery] = useState("");
  const needle = query.trim().toLowerCase();
  const rows = useMemo<FilterRow[]>(
    () => [
      { kind: "mine" as const, id: "me" },
      ...agents.map((agent) => ({ kind: "agent" as const, id: agent.slug })),
      { kind: "unassigned" as const, id: "unassigned" },
    ],
    [agents],
  );
  const visibleStages = STAGES.filter((stage) =>
    t(`ide.pipeline.step.${stage}`).toLowerCase().includes(needle),
  );
  const visibleRows = rows.filter((row) => {
    const label =
      row.kind === "mine"
        ? t("ide.filters.me")
        : row.kind === "unassigned"
          ? t("ide.filters.unassigned")
          : (agents.find((agent) => agent.slug === row.id)?.label ?? row.id);
    return label.toLowerCase().includes(needle);
  });
  const virtualizer = useVirtualizer({
    count: visibleRows.length,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 28,
    overscan: 12,
    initialRect: { width: 220, height: 144 },
  });
  const count = workspaceFilterCount(filter);

  const toggleStage = (stage: (typeof STAGES)[number]) => {
    const on = filter.stages.includes(stage as never);
    const stages = on
      ? filter.stages.filter((own) => own !== stage)
      : [...filter.stages, stage as (typeof filter.stages)[number]];
    onChange({ ...filter, stages: stages as WorkspaceCardFilter["stages"] });
  };

  return (
    <Popover
      open={open}
      onOpenChange={(next) => {
        if (!next) {
          setQuery("");
        }
        onOpenChange(next);
      }}
    >
      <PopoverTrigger asChild>{trigger}</PopoverTrigger>
      <PopoverContent
        align="start"
        className="w-[490px] bg-surface-elevated p-0"
        data-testid="workspace-filters"
      >
        <Command shouldFilter={false}>
          <div className="flex items-center gap-2 border-b border-border-hairline px-3">
            <CommandInput
              value={query}
              onValueChange={setQuery}
              placeholder={t("ide.filters.search")}
              className="h-10 border-0"
            />
            <kbd className="rounded border border-border-hairline px-1 font-mono text-[10px] text-text-muted">
              {t("ide.filters.esc")}
            </kbd>
          </div>
          <CommandList className="max-h-none overflow-visible">
            {visibleStages.length === 0 && visibleRows.length === 0 ? (
              <CommandEmpty>{t("ide.filters.empty")}</CommandEmpty>
            ) : null}
            <div className="grid grid-cols-2 gap-2 p-2">
              <div>
                <p className="flex items-center justify-between px-2 py-1 text-[10.5px] font-semibold text-text-muted">
                  <span>{t("ide.filters.stage")}</span>
                  <span>{t("ide.filters.selected", { count: filter.stages.length })}</span>
                </p>
                {visibleStages.map((stage) => {
                  const on = filter.stages.includes(stage as never);
                  const label = t(`ide.pipeline.step.${stage}`);
                  return (
                    <button
                      key={stage}
                      type="button"
                      className="flex h-7 w-full items-center gap-2 rounded px-2 text-[12px]"
                      onClick={() => toggleStage(stage)}
                    >
                      <Checkbox checked={on} aria-hidden />
                      <span
                        className={cn(
                          "grid size-4 place-items-center rounded text-[9px] font-bold",
                          STAGE_TILE[stage],
                        )}
                      >
                        {label.slice(0, 1)}
                      </span>
                      <span className="flex-1 text-left">{label}</span>
                      <span className="text-[10.5px] text-text-muted">
                        {stageCounts[stage] ?? 0}
                      </span>
                    </button>
                  );
                })}
              </div>
              <div>
                <p className="px-2 py-1 text-[10.5px] font-semibold text-text-muted">
                  {t("ide.filters.mineAgent")}
                </p>
                <div ref={parentRef} className="max-h-36 overflow-auto">
                  <div style={{ height: virtualizer.getTotalSize(), position: "relative" }}>
                    {virtualizer.getVirtualItems().map((item) => {
                      const row = visibleRows[item.index];
                      if (!row) {
                        return null;
                      }
                      const label =
                        row.kind === "mine"
                          ? t("ide.filters.me")
                          : row.kind === "unassigned"
                            ? t("ide.filters.unassigned")
                            : (agents.find((agent) => agent.slug === row.id)?.label ?? row.id);
                      return (
                        <div
                          key={`${row.kind}-${row.id}`}
                          className="absolute top-0 left-0 w-full"
                          style={{ transform: `translateY(${item.start}px)` }}
                        >
                          <button
                            type="button"
                            className="flex h-7 w-full items-center gap-2 rounded px-2 text-[12px]"
                            onClick={() => {
                              if (row.kind === "mine") {
                                onChange({ ...filter, mine: !filter.mine });
                              } else if (row.kind === "unassigned") {
                                onChange({ ...filter, unassigned: !filter.unassigned });
                              } else {
                                const on = filter.agents.includes(row.id);
                                onChange({
                                  ...filter,
                                  agents: on
                                    ? filter.agents.filter((slug) => slug !== row.id)
                                    : [...filter.agents, row.id],
                                });
                              }
                            }}
                          >
                            <Checkbox
                              checked={
                                row.kind === "mine"
                                  ? filter.mine
                                  : row.kind === "unassigned"
                                    ? filter.unassigned
                                    : filter.agents.includes(row.id)
                              }
                              aria-hidden
                            />
                            <span className="grid size-4 place-items-center rounded bg-accent-muted text-[9px] font-bold text-accent-brand">
                              {label.slice(0, 1)}
                            </span>
                            <span className="flex-1 text-left">{label}</span>
                            <span className="text-[10.5px] text-text-muted">
                              {row.kind === "mine"
                                ? mineCount
                                : (agents.find((agent) => agent.slug === row.id)?.count ?? "")}
                            </span>
                          </button>
                        </div>
                      );
                    })}
                  </div>
                </div>
                <p className="mt-2 px-2 py-1 text-[10.5px] font-semibold text-text-muted">
                  {t("ide.filters.sortBy")}
                </p>
                {SORTS.map((sort) => (
                  <button
                    key={sort}
                    type="button"
                    className="flex h-7 w-full items-center gap-2 rounded px-2 text-[12px]"
                    onClick={() => onChange({ ...filter, sort })}
                  >
                    <span
                      className={cn(
                        "size-3.5 rounded-full border border-border-subtle",
                        filter.sort === sort && "border-4 border-accent-brand",
                      )}
                    />
                    {t(`ide.filters.sort.${sort}`)}
                  </button>
                ))}
              </div>
            </div>
          </CommandList>
          <div className="flex items-center justify-between border-t border-border-hairline px-3 py-2 text-[12px]">
            <div>
              <p>{t("ide.filters.hideDone")}</p>
              <p className="text-[10.5px] text-text-muted">{t("ide.filters.hideDoneHint")}</p>
            </div>
            <Switch
              checked={filter.hideDone}
              onCheckedChange={(hideDone) => onChange({ ...filter, hideDone })}
              aria-label={t("ide.filters.hideDone")}
            />
          </div>
          <div className="flex items-center justify-between border-t border-border-hairline px-3 py-2 text-[11px] text-text-muted">
            <button
              type="button"
              className="font-medium text-accent-brand"
              onClick={() =>
                onChange({
                  ...filter,
                  stages: [],
                  agents: [],
                  mine: false,
                  unassigned: false,
                  hideDone: true,
                  sort: "recent",
                })
              }
            >
              {t("ide.sidebar.clear")}
            </button>
            <span className="flex items-center gap-2">
              {t("ide.filters.matching", { count: matching })}
              <button
                type="button"
                className="inline-flex items-center gap-1 rounded-md bg-accent-brand px-2 py-0.5 text-accent-brand-foreground"
                onClick={() => onOpenChange(false)}
              >
                <Check className="size-3" aria-hidden />
                {t("ide.filters.done")}
              </button>
            </span>
          </div>
          <span className="sr-only">{count}</span>
        </Command>
      </PopoverContent>
    </Popover>
  );
}
