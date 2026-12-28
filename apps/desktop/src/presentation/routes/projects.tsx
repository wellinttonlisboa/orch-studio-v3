import { createFileRoute } from "@tanstack/react-router";
import { useState } from "react";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { CloneRepositoryDialog } from "@/presentation/features/projects/add/CloneRepositoryDialog";
import { OpenFolderDialog } from "@/presentation/features/projects/add/OpenFolderDialog";
import { ProjectsHub } from "@/presentation/features/projects/ProjectsHub";

export const Route = createFileRoute("/projects")({
  component: ProjectsPage,
});

function ProjectsPage() {
  const { activeProjectId } = useActiveProject();
  const [registerOpen, setRegisterOpen] = useState(false);
  const [cloneOpen, setCloneOpen] = useState(false);

  return (
    <>
      <ProjectsHub
        activeProjectId={activeProjectId}
        onOpenClone={() => setCloneOpen(true)}
        onOpenRegister={() => setRegisterOpen(true)}
      />
      <OpenFolderDialog open={registerOpen} onClose={() => setRegisterOpen(false)} />
      <CloneRepositoryDialog open={cloneOpen} onClose={() => setCloneOpen(false)} />
    </>
  );
}
