import { useNavigate } from "@tanstack/react-router";
import { Plus } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import { useListInitiatives } from "@/application/useCases/initiative/useListInitiatives";
import { useNeedsYouAcrossProjects } from "@/application/useCases/needsYou/useNeedsYouAcrossProjects";
import { useEndedToday } from "@/application/useCases/overview/useEndedToday";
import { useQueuedRequests } from "@/application/useCases/requestQueue/useQueuedRequests";
import { Button } from "@/presentation/components/ui/button";
import { MissionControlCapacity } from "@/presentation/features/mission-control/MissionControlCapacity";
import { MissionControlFinished } from "@/presentation/features/mission-control/MissionControlFinished";
import { MissionControlNeedsYou } from "@/presentation/features/mission-control/MissionControlNeedsYou";
import { MissionControlProjects } from "@/presentation/features/mission-control/MissionControlProjects";
import { MissionControlQueue } from "@/presentation/features/mission-control/MissionControlQueue";
import { MissionControlRunning } from "@/presentation/features/mission-control/MissionControlRunning";
import {
  type MissionControlFilter,
  MissionControlTabs,
} from "@/presentation/features/mission-control/MissionControlTabs";
import { MissionControlUsage } from "@/presentation/features/mission-control/MissionControlUsage";
import { missionControlAllCount } from "@/presentation/features/mission-control/missionControlCounts";
import {
  initiativeCardIds,
  initiativeRunIds,
  needsInitiativeCount,
  needsYouCardId,
  runningInitiativeCount,
} from "@/presentation/features/mission-control/missionControlInitiativeCounts";
import { NewRequestDialog } from "@/presentation/features/mission-control/NewRequestDialog";
import { RunPeekSheet } from "@/presentation/features/mission-control/RunPeekSheet";

type Peek = {
  projectId: string;
  runId: string;
  title: string;
  conversationId?: string | null;
};

/** Every project, live. */
export function MissionControl() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const working = useWorkingAgents(true).data ?? [];
  const queued = useQueuedRequests().data ?? [];
  const needsYou = useNeedsYouAcrossProjects();
  const ended = useEndedToday(20);
  const initiatives = useListInitiatives().data ?? [];
  const [filter, setFilter] = useState<MissionControlFilter>("all");
  const [peek, setPeek] = useState<Peek | null>(null);
  const [requestFor, setRequestFor] = useState<string | null | undefined>(undefined);
  const childRuns = initiativeRunIds(initiatives);
  const standalone = working.filter((own) => !childRuns.has(own.run.id));
  const running = standalone.length + runningInitiativeCount(initiatives);
  const childCards = initiativeCardIds(initiatives);
  const needs =
    needsYou.items.filter((row) => {
      const cardId = needsYouCardId(row.item);
      return !(cardId && childCards.has(cardId));
    }).length + needsInitiativeCount(initiatives);
  const finished = ended.data?.total ?? 0;
  const all = missionControlAllCount({
    running,
    needs,
    queued: queued.length,
    finished,
  });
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
  const show = (own: MissionControlFilter) => filter === "all" || filter === own;
  return (
    <div className="mx-auto w-full max-w-[90rem] space-y-6" data-testid="mission-control">
      <header className="flex items-center justify-between gap-4">
        <div>
          <h1 className="min-h-8 text-2xl font-bold tracking-tight">{t("nav.mission-control")}</h1>
          <p className="text-xs text-text-muted">{t("missionControl.live")}</p>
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
      <MissionControlTabs
        filter={filter}
        counts={{
          all,
          running,
          needs,
          queued: queued.length,
          finished,
        }}
        onFilter={setFilter}
      />
      {show("needs") ? <MissionControlNeedsYou /> : null}
      {show("running") ? <MissionControlRunning onOpen={setPeek} /> : null}
      {show("queued") ? <MissionControlQueue /> : null}
      {filter === "all" ? <MissionControlProjects onRequest={(id) => setRequestFor(id)} /> : null}
      {filter === "all" ? <MissionControlCapacity /> : null}
      {filter === "all" ? <MissionControlUsage /> : null}
      {show("finished") ? <MissionControlFinished onOpen={setPeek} /> : null}
      <RunPeekSheet peek={peek} onClose={() => setPeek(null)} />
      <NewRequestDialog
        open={requestFor !== undefined}
        projectId={requestFor ?? null}
        onOpenChange={(open) => {
          if (!open) {
            setRequestFor(undefined);
          }
        }}
        onStarted={(result, workType, projectId) => {
          if ((workType === "chat" || workType === "quick_task") && result.runId) {
            setPeek({
              projectId,
              runId: result.runId,
              title: "",
              conversationId: result.sessionId,
            });
          }
        }}
        onInitiative={(initiativeId) => {
          void navigate({
            to: "/initiatives/$initiativeId",
            params: { initiativeId },
          });
        }}
      />
    </div>
  );
}
