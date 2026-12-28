import { useHasWork } from "@/application/useCases/overview/useHasWork";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import type { Project } from "@/domain/project/project";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { AgentsZone } from "@/presentation/features/agent-updates/AgentsZone";
import { AgentUpdatesNotice } from "@/presentation/features/agent-updates/AgentUpdatesNotice";
import { FirstProject } from "@/presentation/features/home/FirstProject";
import { FirstSteps } from "@/presentation/features/home/FirstSteps";
import { HomeGreeting } from "@/presentation/features/home/HomeGreeting";
import { HomeNumbers } from "@/presentation/features/home/HomeNumbers";
import { NeedsYouZone } from "@/presentation/features/home/NeedsYouZone";
import { PlansZone } from "@/presentation/features/home/PlansZone";
import { ProjectsZone } from "@/presentation/features/home/ProjectsZone";
import { RoutinesZone } from "@/presentation/features/home/RoutinesZone";
import { SpendZone } from "@/presentation/features/home/SpendZone";
import { SprintZone } from "@/presentation/features/home/SprintZone";
import { TodayZone } from "@/presentation/features/home/TodayZone";
import { WorkingZone } from "@/presentation/features/home/WorkingZone";

/** Every project at once: what waits for the person first, then who works, and the numbers. */
export function HomeOverview() {
  const { projectsQuery, activeProject } = useActiveProject();
  return (
    <div className="mx-auto w-full max-w-[90rem]" data-testid="home-overview">
      {projectsQuery.error ? <RequestErrorText error={projectsQuery.error} /> : null}
      {projectsQuery.data?.length === 0 ? <FirstProject /> : null}
      {/* What was picked for one project does not go to another. */}
      {activeProject ? <ProjectsOverview project={activeProject} key={activeProject.id} /> : null}
    </div>
  );
}

/** One zone below the other, in the whole width. Each is there when it has something to say. */
function ProjectsOverview({ project }: { project: Project }) {
  const works = useHasWork(project.id);
  return (
    <div className="space-y-6">
      <HomeGreeting project={project} />
      {works === false ? <FirstSteps /> : null}
      {works ? (
        <>
          <AgentUpdatesNotice />
          <HomeNumbers />
        </>
      ) : null}
      <PlansZone />
      <NeedsYouZone silent={!works} />
      <WorkingZone silent={!works} />
      <ProjectsZone />
      {works === false ? <AgentsZone /> : null}
      <SprintZone projectId={project.id} />
      <RoutinesZone />
      <SpendZone />
      <TodayZone />
    </div>
  );
}
