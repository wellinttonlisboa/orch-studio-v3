import { useState } from "react";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import type { Project } from "@/domain/project/project";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { AgentsPlanZone } from "@/presentation/features/home/AgentsPlanZone";
import { FirstProject } from "@/presentation/features/home/FirstProject";
import { FirstSteps } from "@/presentation/features/home/FirstSteps";
import { HomeGreeting } from "@/presentation/features/home/HomeGreeting";
import { NeedsYouZone } from "@/presentation/features/home/NeedsYouZone";
import { ProjectsZone } from "@/presentation/features/home/ProjectsZone";
import { RunningNowZone } from "@/presentation/features/home/RunningNowZone";
import { TodayZone } from "@/presentation/features/home/TodayZone";
import { UsageTodayZone } from "@/presentation/features/home/UsageTodayZone";
import { RunPeekSheet } from "@/presentation/features/mission-control/RunPeekSheet";

type Peek = { projectId: string; runId: string; title: string };

/** The open project: what waits, who works, how to begin, and today's usage. */
export function HomeOverview() {
  const { projectsQuery, activeProject } = useActiveProject();
  return (
    <div className="mx-auto w-full max-w-[90rem]" data-testid="home-overview">
      {projectsQuery.error ? <RequestErrorText error={projectsQuery.error} /> : null}
      {projectsQuery.data?.length === 0 ? <FirstProject /> : null}
      {activeProject ? <ProjectsOverview project={activeProject} key={activeProject.id} /> : null}
    </div>
  );
}

function ProjectsOverview({ project }: { project: Project }) {
  const [peek, setPeek] = useState<Peek | null>(null);
  return (
    <div className="space-y-6">
      <HomeGreeting project={project} />
      <NeedsYouZone projectId={project.id} silent />
      <RunningNowZone projectId={project.id} onOpen={setPeek} />
      <FirstSteps />
      <ProjectsZone projectId={project.id} />
      <AgentsPlanZone />
      <UsageTodayZone projectId={project.id} />
      <TodayZone projectId={project.id} />
      <RunPeekSheet peek={peek} onClose={() => setPeek(null)} />
    </div>
  );
}
