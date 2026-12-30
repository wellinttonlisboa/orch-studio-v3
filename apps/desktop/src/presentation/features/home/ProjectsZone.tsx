import { Link, useNavigate } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useDoctorReport } from "@/application/useCases/doctor/useDoctorReport";
import { useProjectStandings } from "@/application/useCases/projects/useProjectStandings";
import { useProjectCatalogMutations } from "@/application/useCases/useProjectCatalogMutations";
import { useProjects } from "@/application/useCases/useProjects";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import { healthIssuesOf } from "@/domain/doctor/healthIssuesOf";
import { iconOf } from "@/domain/project/projectIcon";
import { Button } from "@/presentation/components/ui/button";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { HomeRow } from "@/presentation/features/home/HomeRow";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { ProjectStateLine } from "@/presentation/features/projects/ProjectStateLine";
import { projectState } from "@/presentation/features/projects/projectState";

/** The page of the projects has the others. */
const MOST = 6;

/** Where each project stands. `projectId` keeps only the open project. */
export function ProjectsZone({ projectId }: { projectId?: string } = {}) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const projects = useProjects().data ?? [];
  const hub = useProjectsHub().data;
  const standingOf = useProjectStandings();
  const doctor = useDoctorReport(projectId ?? null);
  const health = doctor.data ? healthIssuesOf(doctor.data.checks) : null;
  const { activateProject } = useProjectCatalogMutations();
  const open = async (projectId: string) => {
    await activateProject.mutateAsync(projectId);
    await navigate({ to: "/board" });
  };
  return (
    <HomeZone
      title={t("home.projects.title")}
      aside={
        <Button asChild size="xs" variant="ghost">
          <Link to="/projects">{t("projects.picker.all")}</Link>
        </Button>
      }
      data-testid="home-projects"
    >
      <HomeFrame>
        <ul>
          {(projectId
            ? projects.filter((own) => own.id === projectId)
            : projects.slice(0, MOST)
          ).map((project) => {
            const entry = hub?.find((own) => own.id === project.id);
            const git = entry?.git;
            const branch = git?.hasGit ? git.currentBranch : t("projects.hub.git.absent");
            const changes = git?.dirtyChangeCount ?? 0;
            const text = projectId
              ? [changes > 0 ? t("projects.changes", { count: changes }) : null]
              : [branch, changes > 0 && t("projects.changes", { count: changes })];
            return (
              <HomeRow
                key={project.id}
                className="px-4 py-3"
                mark={<ProjectTile icon={iconOf(project)} />}
                title={project.displayName}
                text={entry ? text.filter(Boolean).join(" · ") : project.path}
              >
                {entry ? (
                  <>
                    <span className="hidden w-44 shrink-0 md:block">
                      {projectId && health === null ? null : (
                        <ProjectStateLine
                          state={
                            projectId
                              ? health && health > 0
                                ? { kind: "health", count: health }
                                : { kind: "fine", count: 0 }
                              : projectState(entry, standingOf(project.id))
                          }
                        />
                      )}
                    </span>
                    <span className="hidden w-40 shrink-0 text-xs text-text-secondary lg:block">
                      {t("projects.cardsInProgress", { count: entry.counts.activeCards })}
                    </span>
                  </>
                ) : null}
                <Button
                  size="sm"
                  variant="docked"
                  className="shrink-0 text-xs"
                  disabled={activateProject.isPending}
                  onClick={() => void open(project.id)}
                >
                  {t("home.openBoard")}
                </Button>
              </HomeRow>
            );
          })}
        </ul>
      </HomeFrame>
    </HomeZone>
  );
}
