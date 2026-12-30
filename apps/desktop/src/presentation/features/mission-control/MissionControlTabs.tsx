import { useTranslation } from "react-i18next";
import { Badge } from "@/presentation/components/ui/badge";
import { Tabs, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { cn } from "@/presentation/lib/cn";

export type MissionControlFilter = "all" | "running" | "needs" | "queued" | "finished";

type Counts = Record<MissionControlFilter, number>;

const TONE: Record<MissionControlFilter, string> = {
  all: "bg-accent-muted text-accent-brand",
  running: "bg-[#dbeafe] text-status-blue",
  needs: "bg-[#fef3c7] text-status-amber",
  queued: "bg-[#fef3c7] text-status-amber",
  finished: "bg-[#dcfce7] text-status-emerald",
};

const FILTERS: MissionControlFilter[] = ["all", "running", "needs", "queued", "finished"];

type MissionControlTabsProps = {
  filter: MissionControlFilter;
  counts: Counts;
  onFilter: (filter: MissionControlFilter) => void;
};

/** Full-width underline filters for Mission Control. */
export function MissionControlTabs({ filter, counts, onFilter }: MissionControlTabsProps) {
  const { t } = useTranslation();
  const idle = FILTERS.every((own) => counts[own] === 0);
  return (
    <Tabs
      value={filter}
      onValueChange={(value) => onFilter(value as MissionControlFilter)}
      className="gap-0"
    >
      <div className="flex items-end border-b border-border-hairline">
        <TabsList
          variant="line"
          className="h-9 w-auto flex-1 justify-start gap-1 rounded-none bg-transparent p-0"
        >
          {FILTERS.map((id) => (
            <TabsTrigger
              key={id}
              value={id}
              className={cn(
                "h-9 flex-none rounded-none border-0 bg-transparent px-3 text-xs font-medium text-text-secondary shadow-none",
                "after:bottom-0 after:h-0.5 after:bg-[#6c57ff]",
                "data-[state=active]:bg-transparent data-[state=active]:font-semibold data-[state=active]:text-[#6c57ff] data-[state=active]:shadow-none",
              )}
            >
              {t(`missionControl.filter.${id}`)}
              <Badge
                className={cn(
                  "h-5 min-w-5 rounded-full border-0 px-1.5 text-[11px] font-semibold tabular-nums",
                  idle || counts[id] === 0 ? "bg-surface-docked text-text-muted" : TONE[id],
                )}
              >
                {counts[id]}
              </Badge>
            </TabsTrigger>
          ))}
        </TabsList>
        <span className="mb-2 ml-auto shrink-0 text-xs text-text-muted">
          {t("missionControl.switchKeeps")}
        </span>
      </div>
    </Tabs>
  );
}
