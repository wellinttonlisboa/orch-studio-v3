import { createFileRoute } from "@tanstack/react-router";
import { useState } from "react";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { RegisterProjectDialog } from "@/presentation/components/RegisterProjectDialog";
import { StandaloneRagProjectDialog } from "@/presentation/components/StandaloneRagProjectDialog";
import { StartProjectDialog } from "@/presentation/components/StartProjectDialog";
import { CloneGitHubDialog } from "@/presentation/features/projects/CloneGitHubDialog";
import { ProjectsCatalog } from "@/presentation/features/projects/ProjectsCatalog";

export const Route = createFileRoute("/projects")({
  component: ProjectsPage,
});

function ProjectsPage() {
  const { projectsQuery, activeProjectId, setActiveProjectId } = useActiveProject();
  const [registerOpen, setRegisterOpen] = useState(false);
  const [startOpen, setStartOpen] = useState(false);
  const [standaloneRagOpen, setStandaloneRagOpen] = useState(false);
  const [cloneOpen, setCloneOpen] = useState(false);

  return (
    <>
      <ProjectsCatalog
        projects={projectsQuery.data ?? []}
        isLoading={projectsQuery.isLoading}
        isError={projectsQuery.isError}
        activeProjectId={activeProjectId}
        onOpenClone={() => setCloneOpen(true)}
        onOpenStart={() => setStartOpen(true)}
        onOpenStandaloneRag={() => setStandaloneRagOpen(true)}
        onOpenRegister={() => setRegisterOpen(true)}
      />
      <RegisterProjectDialog open={registerOpen} onClose={() => setRegisterOpen(false)} />
      <StartProjectDialog open={startOpen} onClose={() => setStartOpen(false)} />
      <StandaloneRagProjectDialog
        open={standaloneRagOpen}
        onClose={() => setStandaloneRagOpen(false)}
      />
      <CloneGitHubDialog
        open={cloneOpen}
        onClose={() => setCloneOpen(false)}
        onSuccess={(project) => {
          setActiveProjectId(project.id);
        }}
      />
    </>
  );
}
