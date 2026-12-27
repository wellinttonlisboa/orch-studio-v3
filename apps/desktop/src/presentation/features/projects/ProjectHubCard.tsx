import { Pin } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { Project } from "@/domain/project/project";
import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";
import { iconOf } from "@/domain/project/projectIcon";
import { Button } from "@/presentation/components/ui/button";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { CardMainAction } from "@/presentation/features/projects/CardMainAction";
import { ProjectFacts } from "@/presentation/features/projects/ProjectFacts";
import { ProjectMenu } from "@/presentation/features/projects/ProjectMenu";
import { ProjectStateLine } from "@/presentation/features/projects/ProjectStateLine";
import type { ProjectState } from "@/presentation/features/projects/projectState";
import type { ProjectActions } from "@/presentation/features/projects/useProjectActions";
import { cn } from "@/presentation/lib/cn";

export type ProjectHubItemProps = {
  entry: ProjectHubEntry;
  project: Project;
  state: ProjectState;
  /** The project in use. */
  active: boolean;
  actions: ProjectActions;
};

/** A project in the grid. */
export function ProjectHubCard({ entry, project, state, active, actions }: ProjectHubItemProps) {
  const { t } = useTranslation();
  return (
    <article
      className={cn(
        "flex min-w-0 flex-col gap-3 rounded-[14px] border border-border-hairline bg-surface-elevated px-4 pt-4 pb-3 [contain-intrinsic-size:auto_186px] [content-visibility:auto]",
        active && "border-accent-brand/60",
      )}
      aria-label={project.displayName}
      data-testid="hub-project-card"
    >
      <header className="flex items-center gap-3">
        <ProjectTile icon={iconOf(project)} />
        <div className="min-w-0 flex-1">
          <h3 className="flex items-center gap-1.5 text-[15px] font-semibold">
            <span className="truncate">{project.displayName}</span>
            {project.favorite ? (
              <Pin className="size-3.5 shrink-0 text-accent-brand-bright" aria-hidden />
            ) : null}
          </h3>
          <p className="truncate font-mono text-xs text-text-muted" title={entry.path}>
            {entry.shortPath}
          </p>
        </div>
        <ProjectMenu project={project} actions={actions} />
      </header>
      <ProjectStateLine state={state} />
      <ProjectFacts entry={entry} />
      <footer className="mt-auto flex items-center justify-end gap-1.5 border-t border-border-hairline pt-2.5">
        {entry.layout.initialized ? null : (
          <Button
            size="sm"
            variant="ghost"
            disabled={actions.busy}
            onClick={() => actions.prepare(entry)}
          >
            {t("projects.prepare")}
          </Button>
        )}
        <CardMainAction projectId={project.id} actions={actions} />
        <Button
          size="sm"
          variant="outline"
          disabled={actions.busy}
          data-testid="hub-project-open"
          onClick={() => void actions.open(project.id)}
        >
          {t("projects.hub.action.open")}
        </Button>
      </footer>
    </article>
  );
}
