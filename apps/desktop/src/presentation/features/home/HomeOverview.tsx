import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { FirstProject } from "@/presentation/features/home/FirstProject";
import { HomeNumbers } from "@/presentation/features/home/HomeNumbers";
import { NeedsYouZone } from "@/presentation/features/home/NeedsYouZone";
import { PlansZone } from "@/presentation/features/home/PlansZone";
import { ProjectsZone } from "@/presentation/features/home/ProjectsZone";
import { QuickStart } from "@/presentation/features/home/QuickStart";
import { RoutinesZone } from "@/presentation/features/home/RoutinesZone";
import { SpendZone } from "@/presentation/features/home/SpendZone";
import { SprintZone } from "@/presentation/features/home/SprintZone";
import { TodayZone } from "@/presentation/features/home/TodayZone";
import { WorkingZone } from "@/presentation/features/home/WorkingZone";

/** Every project at once: what waits for the person first, then who works, and the numbers. */
export function HomeOverview() {
  const { t } = useTranslation();
  const { projectsQuery, activeProject } = useActiveProject();
  return (
    <div className="mx-auto w-full max-w-[90rem]" data-testid="home-overview">
      <h1 className="sr-only">{t("nav.home")}</h1>
      {projectsQuery.error ? <RequestErrorText error={projectsQuery.error} /> : null}
      {projectsQuery.data?.length === 0 ? <FirstProject /> : null}
      {activeProject ? (
        <div className="space-y-6">
          {/* What was picked for one project does not go to another. */}
          <QuickStart project={activeProject} key={activeProject.id} />
          <HomeNumbers />
          <div className="grid items-start gap-x-7 gap-y-6 xl:grid-cols-[minmax(0,1fr)_23rem]">
            <div className="min-w-0 space-y-6">
              <NeedsYouZone />
              <WorkingZone />
              <ProjectsZone />
              <TodayZone />
            </div>
            <div className="min-w-0 space-y-6">
              <SpendZone />
              <PlansZone />
              <SprintZone projectId={activeProject.id} />
              <RoutinesZone />
            </div>
          </div>
        </div>
      ) : null}
    </div>
  );
}
