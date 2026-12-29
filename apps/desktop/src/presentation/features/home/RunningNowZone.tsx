import { Link } from "@tanstack/react-router";
import { ArrowRight } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useStopRun } from "@/application/useCases/agentRun/useStopRun";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import { useQueuedRequests } from "@/application/useCases/requestQueue/useQueuedRequests";
import { useProjects } from "@/application/useCases/useProjects";
import { CliLogo } from "@/presentation/components/CliLogo";
import { Button } from "@/presentation/components/ui/button";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { runLine } from "@/presentation/features/home/runLine";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";

type RunningNowZoneProps = {
  projectId: string;
  onOpen: (work: { projectId: string; runId: string; title: string }) => void;
};

/** Agents at work in the open project, and a line about the others. */
export function RunningNowZone({ projectId, onOpen }: RunningNowZoneProps) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const { elapsed } = useFormats();
  const stop = useStopRun();
  const projects = useProjects().data ?? [];
  const agents = useWorkingAgents(true).data ?? [];
  const queued = useQueuedRequests().data ?? [];
  const here = agents.filter((own) => own.projectId === projectId);
  const others = agents.filter((own) => own.projectId !== projectId);
  const otherNames = [
    ...new Set(
      others.map(
        (own) => projects.find((p) => p.id === own.projectId)?.displayName ?? own.projectName,
      ),
    ),
  ];
  const queuedElsewhere = queued.filter((own) => own.projectId !== projectId);
  const queuedName = projects.find((own) => own.id === queuedElsewhere[0]?.projectId)?.displayName;
  if (here.length === 0 && others.length === 0 && queuedElsewhere.length === 0) {
    return null;
  }
  return (
    <HomeZone title={t("home.running.title")} count={here.length} data-testid="home-working">
      <HomeFrame>
        <ul>
          {here.map((own) => (
            <li key={own.run.id} className="flex items-center gap-3 px-4 py-3">
              <CliLogo slug={own.run.providerSlug} className="size-7" />
              <div className="min-w-0 flex-1">
                <p className="truncate text-[13px] font-semibold text-text-primary">
                  {own.title || cliName(own.run.providerSlug)}
                </p>
                <p className="truncate text-xs text-text-muted">{runLine(own, t)}</p>
              </div>
              <span className="inline-flex w-[86px] shrink-0 items-center justify-end gap-1.5 text-xs font-medium text-status-blue tabular-nums">
                <span className="size-2 rounded-full bg-status-blue" />
                {elapsed(Date.now() - own.run.startedAtUnixMs)}
              </span>
              <div className="flex shrink-0 items-center gap-1.5">
                <Button
                  size="sm"
                  variant="docked"
                  className="h-7 px-2.5 text-xs"
                  onClick={() => onOpen({ projectId, runId: own.run.id, title: own.title })}
                >
                  {t("home.open")}
                </Button>
                <Button
                  size="sm"
                  variant="outline"
                  className="h-7 px-2.5 text-xs text-status-rose"
                  onClick={() => stop.mutate({ projectId, runId: own.run.id })}
                >
                  {t("home.stop")}
                </Button>
              </div>
            </li>
          ))}
        </ul>
        {others.length > 0 || queuedElsewhere.length > 0 ? (
          <div className="flex items-center justify-between border-t border-border-hairline bg-surface-canvas/70 px-4 py-2 text-xs text-text-muted">
            <span>
              {t("home.running.others", {
                count: others.length,
                projects: otherNames.join(` ${t("home.and")} `),
              })}
              {queuedElsewhere.length > 0 && queuedName
                ? ` ${t("home.running.queued", { count: queuedElsewhere.length, project: queuedName })}`
                : ""}
            </span>
            <Link
              to="/mission-control"
              className="inline-flex items-center gap-1 font-medium text-accent-brand-bright"
            >
              {t("home.openMissionControl")}
              <ArrowRight className="size-3.5 shrink-0" aria-hidden />
            </Link>
          </div>
        ) : null}
      </HomeFrame>
    </HomeZone>
  );
}
