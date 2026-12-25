import { createFileRoute } from "@tanstack/react-router";
import { useState } from "react";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { RegisterProjectDialog } from "@/presentation/components/RegisterProjectDialog";
import { CloneGitHubDialog } from "@/presentation/features/projects/CloneGitHubDialog";
import { ProjectsHub } from "@/presentation/features/projects/ProjectsHub";

export const Route = createFileRoute("/projects")({
  component: ProjectsPage,
});

function ProjectsPage() {
  const { activeProjectId, setActiveProjectId } = useActiveProject();
  const [registerOpen, setRegisterOpen] = useState(false);
  const [cloneOpen, setCloneOpen] = useState(false);

  return (
    <>
      <ProjectsHub
        activeProjectId={activeProjectId}
        onOpenClone={() => setCloneOpen(true)}
        onOpenRegister={() => setRegisterOpen(true)}
      />
      <RegisterProjectDialog open={registerOpen} onClose={() => setRegisterOpen(false)} />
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
