import type { Project } from "@/domain/project/project";
import { iconOf } from "@/domain/project/projectIcon";
import { ProjectTile } from "@/presentation/components/ui/project-tile";

/** The project of a row, by its icon. */
export function ProjectMark({ project }: { project: Project | undefined }) {
  return project ? (
    <span title={project.displayName} className="flex shrink-0">
      <ProjectTile icon={iconOf(project)} size="sm" />
      <span className="sr-only">{project.displayName}</span>
    </span>
  ) : null;
}
