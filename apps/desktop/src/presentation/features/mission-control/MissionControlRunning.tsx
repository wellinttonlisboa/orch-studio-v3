import { useTranslation } from "react-i18next";
import { useStopRun } from "@/application/useCases/agentRun/useStopRun";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import { useListInitiatives } from "@/application/useCases/initiative/useListInitiatives";
import { useProjects } from "@/application/useCases/useProjects";
import { CliLogo } from "@/presentation/components/CliLogo";
import { Button } from "@/presentation/components/ui/button";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { runLine } from "@/presentation/features/home/runLine";
import { MissionControlInitiativeRunning } from "@/presentation/features/mission-control/MissionControlInitiativeRunning";
import {
  initiativeRunIds,
  runningInitiativeCount,
} from "@/presentation/features/mission-control/missionControlInitiativeCounts";
import { ProjectBadge } from "@/presentation/features/mission-control/ProjectBadge";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";

type Peek = { projectId: string; runId: string; title: string };

/** Agents at work in every project. Open shows a preview without switching. */
export function MissionControlRunning({ onOpen }: { onOpen: (peek: Peek) => void }) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const { elapsed } = useFormats();
  const stop = useStopRun();
  const projects = useProjects().data ?? [];
  const agents = useWorkingAgents(true).data ?? [];
  const initiatives = useListInitiatives().data ?? [];
  const childRuns = initiativeRunIds(initiatives);
  const standalone = agents.filter((own) => !childRuns.has(own.run.id));
  const runningInitiatives = runningInitiativeCount(initiatives);
  if (standalone.length === 0 && runningInitiatives === 0) {
    return null;
  }
  return (
    <HomeZone
      title={t("home.running.title")}
      count={standalone.length + runningInitiatives}
      aside={<span className="text-xs text-text-muted">{t("missionControl.running.aside")}</span>}
      data-testid="mission-running"
    >
      <HomeFrame>
        <ul className="divide-y divide-border-hairline">
          <MissionControlInitiativeRunning />
          {standalone.map((own) => {
            const project = projects.find((item) => item.id === own.projectId);
            return (
              <li key={own.run.id} className="flex items-center gap-3 px-4 py-3">
                <CliLogo slug={own.run.providerSlug} className="size-7" />
                <div className="min-w-0 flex-1">
                  <p className="truncate text-[13px] font-semibold text-text-primary">
                    {own.title || cliName(own.run.providerSlug)}
                  </p>
                  <p className="truncate text-xs text-text-muted">{runLine(own, t)}</p>
                </div>
                <span className="w-[144px] shrink-0">
                  <ProjectBadge project={project} name={own.projectName} />
                </span>
                <span className="inline-flex w-[86px] shrink-0 items-center justify-end gap-1.5 text-xs font-medium text-status-blue tabular-nums">
                  <span className="size-2 rounded-full bg-status-blue" />
                  {elapsed(Date.now() - own.run.startedAtUnixMs)}
                </span>
                <div className="flex shrink-0 items-center gap-1.5">
                  <Button
                    size="sm"
                    variant="docked"
                    className="h-7 px-2.5 text-xs"
                    onClick={() =>
                      onOpen({ projectId: own.projectId, runId: own.run.id, title: own.title })
                    }
                  >
                    {t("home.open")}
                  </Button>
                  <Button
                    size="sm"
                    variant="outline"
                    className="h-7 px-2.5 text-xs text-status-rose"
                    onClick={() => stop.mutate({ projectId: own.projectId, runId: own.run.id })}
                  >
                    {t("home.stop")}
                  </Button>
                </div>
              </li>
            );
          })}
        </ul>
      </HomeFrame>
    </HomeZone>
  );
}
