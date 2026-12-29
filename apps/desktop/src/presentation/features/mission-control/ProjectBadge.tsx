import type { Project } from "@/domain/project/project";
import { iconOf } from "@/domain/project/projectIcon";
import { ProjectTile } from "@/presentation/components/ui/project-tile";

/** The project of a Mission Control row, with its tile and its name. */
export function ProjectBadge({ project, name }: { project: Project | undefined; name: string }) {
  return (
    <span className="inline-flex shrink-0 items-center gap-1.5 rounded-md border border-border-hairline bg-surface-canvas px-2 py-0.5 text-[11.5px] font-medium text-text-primary">
      {project ? (
        <ProjectTile
          icon={iconOf(project)}
          size="sm"
          className="size-[18px] rounded-[5px] text-[8.5px]"
        />
      ) : null}
      <span>{project?.displayName ?? name}</span>
    </span>
  );
}
