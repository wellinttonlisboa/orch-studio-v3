import { Pin } from "lucide-react";
import { useTranslation } from "react-i18next";
import { iconOf } from "@/domain/project/projectIcon";
import { Button } from "@/presentation/components/ui/button";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { ProjectFacts } from "@/presentation/features/projects/ProjectFacts";
import type { ProjectHubItemProps } from "@/presentation/features/projects/ProjectHubCard";
import { ProjectMenu } from "@/presentation/features/projects/ProjectMenu";
import { ProjectStateLine } from "@/presentation/features/projects/ProjectStateLine";
import { cn } from "@/presentation/lib/cn";

/** A project in the list. */
export function ProjectHubListRow({ entry, project, state, active, actions }: ProjectHubItemProps) {
  const { t } = useTranslation();
  return (
    <article
      className={cn(
        "flex flex-wrap items-center gap-x-4 gap-y-2 border-l-[3px] border-l-transparent px-3 py-2.5 [contain-intrinsic-size:auto_58px] [content-visibility:auto]",
        active && "border-l-accent-brand",
      )}
      aria-label={project.displayName}
      data-testid="catalog-project-row"
    >
      <div className="flex min-w-48 flex-1 items-center gap-3">
        <ProjectTile icon={iconOf(project)} />
        <div className="min-w-0">
          <h3 className="flex items-center gap-1.5 text-sm font-semibold">
            <span className="truncate">{project.displayName}</span>
            {project.favorite ? (
              <Pin className="size-3.5 shrink-0 text-accent-brand-bright" aria-hidden />
            ) : null}
          </h3>
          <p className="truncate font-mono text-xs text-text-muted" title={entry.path}>
            {entry.shortPath}
          </p>
        </div>
      </div>
      <div className="w-48">
        <ProjectStateLine state={state} />
      </div>
      <div className="w-60 min-w-0 xl:w-72">
        <ProjectFacts entry={entry} />
      </div>
      <div className="ml-auto flex items-center justify-end gap-1.5 xl:w-56">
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
        <Button
          size="sm"
          variant="outline"
          disabled={actions.busy}
          data-testid="hub-project-open"
          onClick={() => void actions.open(project.id)}
        >
          {t("projects.hub.action.open")}
        </Button>
        <ProjectMenu project={project} actions={actions} />
      </div>
    </article>
  );
}
