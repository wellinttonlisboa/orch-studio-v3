import { Plus } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import { useAttentionFeed } from "@/application/useCases/notifications/useAttentionFeed";
import { useEndedToday } from "@/application/useCases/overview/useEndedToday";
import { useQueuedRequests } from "@/application/useCases/requestQueue/useQueuedRequests";
import { useProjects } from "@/application/useCases/useProjects";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import { Button } from "@/presentation/components/ui/button";
import { MissionControlCapacity } from "@/presentation/features/mission-control/MissionControlCapacity";
import { MissionControlFinished } from "@/presentation/features/mission-control/MissionControlFinished";
import { MissionControlNeedsYou } from "@/presentation/features/mission-control/MissionControlNeedsYou";
import { MissionControlProjects } from "@/presentation/features/mission-control/MissionControlProjects";
import { MissionControlQueue } from "@/presentation/features/mission-control/MissionControlQueue";
import { MissionControlRunning } from "@/presentation/features/mission-control/MissionControlRunning";
import { MissionControlUsage } from "@/presentation/features/mission-control/MissionControlUsage";
import { NewRequestDialog } from "@/presentation/features/mission-control/NewRequestDialog";
import { RunPeekSheet } from "@/presentation/features/mission-control/RunPeekSheet";
import { cn } from "@/presentation/lib/cn";

type Filter = "all" | "running" | "needs" | "queued" | "finished";
type Peek = { projectId: string; runId: string; title: string };

/** Every project, live. */
export function MissionControl() {
  const { t } = useTranslation();
  const projects = useProjects().data ?? [];
  const hub = useProjectsHub().data ?? [];
  const working = useWorkingAgents(true).data ?? [];
  const queued = useQueuedRequests().data ?? [];
  const feed = useAttentionFeed().data ?? [];
  const ended = useEndedToday(20);
  const [filter, setFilter] = useState<Filter>("all");
  const [peek, setPeek] = useState<Peek | null>(null);
  const [requestFor, setRequestFor] = useState<string | null | undefined>(undefined);
  const needs =
    feed.filter((own) => own.acknowledgedAtUnixMs === null).length +
    hub.filter((own) => own.doctor.failCount + own.doctor.warnCount > 0).length;
  const finished = ended.data?.total ?? 0;
  const all = working.length + needs + queued.length + finished;
  const chips = useMemo(
    () =>
      [
        { id: "all" as const, count: all },
        { id: "running" as const, count: working.length },
        { id: "needs" as const, count: needs },
        { id: "queued" as const, count: queued.length },
        { id: "finished" as const, count: finished },
      ] as const,
    [all, finished, needs, queued.length, working.length],
  );
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if ((event.metaKey || event.ctrlKey) && event.shiftKey && event.key.toLowerCase() === "n") {
        event.preventDefault();
        setRequestFor(null);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
  const show = (own: Filter) => filter === "all" || filter === own;
  return (
    <div className="mx-auto w-full max-w-[90rem] space-y-6" data-testid="mission-control">
      <header className="flex items-start justify-between gap-4">
        <div className="space-y-1.5">
          <div className="flex items-baseline gap-3">
            <h1 className="min-h-8 text-2xl font-bold tracking-tight">
              {t("nav.mission-control")}
            </h1>
            <p className="text-[13px] text-text-secondary">{t("missionControl.live")}</p>
          </div>
          <div className="flex min-h-6 items-center gap-x-2.5 text-[13px] text-text-secondary">
            <span className="font-medium text-text-primary">
              {t("missionControl.projectCount", { count: projects.length })}
            </span>
            <span className="text-text-muted">·</span>
            <span className="inline-flex items-center gap-1.5 font-medium text-status-blue">
              <span className="size-2 rounded-full bg-status-blue" />
              {t("missionControl.runningCount", { count: working.length })}
            </span>
            <span className="text-text-muted">·</span>
            <span className="font-medium text-status-amber">
              {t("missionControl.queuedCount", { count: queued.length })}
            </span>
            <span className="text-text-muted">·</span>
            <span className="font-medium text-status-amber">
              {t("missionControl.needsCount", { count: needs })}
            </span>
          </div>
        </div>
        <Button
          className="h-9 shrink-0 gap-2 rounded-lg px-3.5 text-[13px] font-semibold"
          onClick={() => setRequestFor(null)}
        >
          <Plus className="size-4 stroke-[2.25]" aria-hidden />
          {t("missionControl.request.title")}
          <kbd className="rounded bg-white/20 px-1.5 py-0.5 font-sans text-[11px] font-medium">
            {t("missionControl.request.shortcut")}
          </kbd>
        </Button>
      </header>
      <div className="flex items-center gap-2">
        {chips.map((chip) => (
          <button
            key={chip.id}
            type="button"
            className={cn(
              "inline-flex h-8 items-center gap-1.5 rounded-lg px-3 text-xs",
              filter === chip.id
                ? "bg-text-primary font-semibold text-white"
                : "border border-border-hairline bg-surface-elevated font-medium text-text-secondary",
            )}
            onClick={() => setFilter(chip.id)}
          >
            {t(`missionControl.filter.${chip.id}`)}
            <span
              className={cn(
                "tabular-nums",
                filter === chip.id ? "text-white/80" : "text-text-muted",
              )}
            >
              {chip.count}
            </span>
          </button>
        ))}
        <span className="ml-auto text-xs text-text-muted">{t("missionControl.switchKeeps")}</span>
      </div>
      {show("needs") ? <MissionControlNeedsYou /> : null}
      {show("running") ? <MissionControlRunning onOpen={setPeek} /> : null}
      {show("queued") ? <MissionControlQueue /> : null}
      {filter === "all" ? <MissionControlProjects onRequest={(id) => setRequestFor(id)} /> : null}
      {filter === "all" ? <MissionControlCapacity /> : null}
      {filter === "all" ? <MissionControlUsage /> : null}
      {show("finished") ? <MissionControlFinished /> : null}
      <RunPeekSheet peek={peek} onClose={() => setPeek(null)} />
      <NewRequestDialog
        open={requestFor !== undefined}
        projectId={requestFor ?? null}
        onOpenChange={(open) => {
          if (!open) {
            setRequestFor(undefined);
          }
        }}
      />
    </div>
  );
}
