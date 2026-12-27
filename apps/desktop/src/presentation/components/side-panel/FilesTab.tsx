import { ProjectFilesPanel } from "@/presentation/components/ProjectFilesPanel";

type FilesTabProps = {
  projectId: string;
  /** Folder of the project to begin at. The worktree of a card is one. */
  root?: string;
};

/** Files of the project, or of the branch of a card. */
export function FilesTab({ projectId, root }: FilesTabProps) {
  return (
    <div className="p-3">
      <ProjectFilesPanel key={root} projectId={projectId} root={root} titled={false} />
    </div>
  );
}
