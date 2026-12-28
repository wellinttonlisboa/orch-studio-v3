import { createFileRoute } from "@tanstack/react-router";
import { useState } from "react";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { CloneRepositoryDialog } from "@/presentation/features/projects/add/CloneRepositoryDialog";
import { OpenFolderDialog } from "@/presentation/features/projects/add/OpenFolderDialog";
import { PrepareFolderDialog } from "@/presentation/features/projects/add/PrepareFolderDialog";
import { ProjectsHub } from "@/presentation/features/projects/ProjectsHub";
import type { AddProjectWay } from "@/presentation/features/projects/toolbar/AddProjectMenu";

export const Route = createFileRoute("/projects")({
  component: ProjectsPage,
});

function ProjectsPage() {
  const { activeProjectId } = useActiveProject();
  const [adding, setAdding] = useState<AddProjectWay | null>(null);
  const close = () => setAdding(null);
  return (
    <>
      <ProjectsHub activeProjectId={activeProjectId} onAdd={setAdding} />
      <OpenFolderDialog open={adding === "open"} onClose={close} />
      <CloneRepositoryDialog open={adding === "clone"} onClose={close} />
      <PrepareFolderDialog open={adding === "prepare"} onClose={close} />
    </>
  );
}
