import { Link, useNavigate } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import { useDoctorHealthIssues } from "@/application/useCases/doctor/useDoctorHealthIssues";
import { useAttentionFeed } from "@/application/useCases/notifications/useAttentionFeed";
import { useQueuedRequests } from "@/application/useCases/requestQueue/useQueuedRequests";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useListedProjects } from "@/application/useCases/useListedProjects";
import { useProjectCatalogMutations } from "@/application/useCases/useProjectCatalogMutations";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import { iconOf } from "@/domain/project/projectIcon";
import { Button } from "@/presentation/components/ui/button";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { ProjectStateLine } from "@/presentation/features/projects/ProjectStateLine";

const ROW_ACTION = "h-7 px-2.5 text-xs";

/** Every project, with a request and the board. */
export function MissionControlProjects({ onRequest }: { onRequest: (projectId: string) => void }) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { activeProjectId, setActiveProjectId } = useActiveProject();
  const projects = useListedProjects().data ?? [];
  const hub = useProjectsHub().data ?? [];
  const working = useWorkingAgents(true).data ?? [];
  const queued = useQueuedRequests().data ?? [];
  const feed = useAttentionFeed().data ?? [];
  const healthOf = useDoctorHealthIssues(projects.map((own) => own.id));
  const { activateProject } = useProjectCatalogMutations();
  const openBoard = (projectId: string) => {
    setActiveProjectId(projectId);
    void activateProject.mutateAsync(projectId);
    void navigate({ to: "/board" });
  };
  return (
    <HomeZone
      title={t("home.projects.title")}
      count={projects.length}
      countTone="docked"
      aside={
        <Link
          to="/projects"
          className="inline-flex h-6 items-center rounded-md px-2 text-xs font-medium"
        >
          {t("projects.picker.all")}
        </Link>
      }
      data-testid="mission-projects"
    >
      <HomeFrame>
        <ul className="divide-y divide-border-hairline">
          {projects.map((project) => {
            const entry = hub.find((own) => own.id === project.id);
            const git = entry?.git;
            const branch = git?.hasGit ? git.currentBranch : t("projects.hub.git.absent");
            const changes = git?.dirtyChangeCount ?? 0;
            const runs = working.filter((own) => own.projectId === project.id).length;
            const waits = queued.filter((own) => own.projectId === project.id).length;
            const needs = feed.filter(
              (own) => own.projectId === project.id && own.acknowledgedAtUnixMs === null,
            ).length;
            const health = healthOf(project.id);
            const line = [
              runs > 0 ? t("missionControl.runningCount", { count: runs }) : null,
              needs > 0 ? t("missionControl.needsCount", { count: needs }) : null,
              waits > 0 ? t("missionControl.queuedCount", { count: waits }) : null,
            ]
              .filter(Boolean)
              .join(" · ");
            return (
              <li key={project.id} className="flex items-center gap-3 px-4 py-3">
                <ProjectTile icon={iconOf(project)} />
                <div className="min-w-0 flex-1">
                  <div className="flex items-center gap-2">
                    <p className="truncate text-[13px] font-semibold">{project.displayName}</p>
                    {project.id === activeProjectId ? (
                      <span className="rounded bg-accent-muted px-1.5 py-0.5 text-[10.5px] font-semibold text-accent-brand-bright">
                        {t("missionControl.active")}
                      </span>
                    ) : null}
                  </div>
                  <p className="truncate text-xs text-text-muted">
                    {[
                      branch,
                      changes > 0
                        ? t("projects.changes", { count: changes })
                        : git?.isClean
                          ? t("missionControl.clean")
                          : null,
                    ]
                      .filter(Boolean)
                      .join(" · ")}
                  </p>
                </div>
                <span
                  className={`w-44 shrink-0 text-[12.5px] font-medium ${waits > 0 && runs === 0 ? "text-status-amber" : "text-status-blue"}`}
                >
                  {line}
                </span>
                <span className="w-44 shrink-0">
                  {health === null ? null : (
                    <ProjectStateLine
                      state={
                        health > 0 ? { kind: "health", count: health } : { kind: "fine", count: 0 }
                      }
                    />
                  )}
                </span>
                <div className="flex shrink-0 items-center gap-1.5">
                  <Button
                    size="sm"
                    variant="outline"
                    className={ROW_ACTION}
                    data-testid={`mission-request-${project.id}`}
                    onClick={() => onRequest(project.id)}
                  >
                    {t("missionControl.request.plus")}
                  </Button>
                  <Button
                    size="sm"
                    variant="outline"
                    className={ROW_ACTION}
                    data-testid={`mission-open-board-${project.id}`}
                    onClick={() => openBoard(project.id)}
                  >
                    {t("home.openBoard")}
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
