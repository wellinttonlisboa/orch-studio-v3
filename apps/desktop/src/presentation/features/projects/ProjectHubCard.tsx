import { GitBranch, Pin } from "lucide-react";
import { useTranslation } from "react-i18next";
import { iconOf } from "@/domain/project/projectIcon";
import { openedAtOf } from "@/domain/project/projectOrder";
import type { ProjectRow } from "@/domain/project/projectRow";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { CardMainAction } from "@/presentation/features/projects/CardMainAction";
import { OpenProjectButton } from "@/presentation/features/projects/OpenProjectButton";
import { ProjectHealth } from "@/presentation/features/projects/ProjectHealth";
import { ProjectMenu } from "@/presentation/features/projects/ProjectMenu";
import { ProjectNow } from "@/presentation/features/projects/ProjectNow";
import { ProjectStages } from "@/presentation/features/projects/ProjectStages";
import type { ProjectActions } from "@/presentation/features/projects/useProjectActions";
import { useFormats } from "@/presentation/hooks/useFormats";
import { cn } from "@/presentation/lib/cn";

const MOST_STACKS = 2;

export type ProjectItemProps = {
  row: ProjectRow;
  /** The project in use. */
  active: boolean;
  actions: ProjectActions;
};

/** A project in the grid. */
export function ProjectHubCard({ row, active, actions }: ProjectItemProps) {
  const { t } = useTranslation();
  const { ago } = useFormats();
  const { project, entry } = row;
  const { git, stacks } = entry;
  const openedAt = openedAtOf(row);
  const check = () => actions.check(project.id);
  return (
    <article
      className={cn(
        "flex min-w-0 flex-col gap-3 rounded-[14px] border border-border-hairline bg-surface-elevated/70 px-4 pt-4 pb-3 [contain-intrinsic-size:auto_256px] [content-visibility:auto]",
        active && "border-accent-brand/60",
      )}
      aria-label={project.displayName}
      data-testid="hub-project-card"
    >
      <header className="flex items-start gap-3">
        <ProjectTile icon={iconOf(project)} className="size-10" />
        <div className="min-w-0 flex-1">
          <h3 className="flex items-center gap-1.5 text-[15px] leading-[21px] font-semibold">
            <span className="truncate">{project.displayName}</span>
            {project.favorite ? (
              <Pin className="size-3.5 shrink-0 text-accent-brand-bright" aria-hidden />
            ) : null}
            {active ? (
              <span className="shrink-0 rounded-md bg-accent-muted px-1.5 text-[11.5px] leading-[18px] text-accent-brand-bright">
                {t("projects.inUse")}
              </span>
            ) : null}
          </h3>
          <p className="truncate text-[12.5px] text-text-muted" title={entry.path}>
            {entry.shortPath}
          </p>
        </div>
        {openedAt > 0 ? (
          <span className="shrink-0 pt-1.5 text-xs text-text-muted">{ago(openedAt)}</span>
        ) : null}
        <ProjectHealth entry={entry} onOpen={check} />
      </header>
      <ProjectNow row={row} onCheck={check} />
      <ProjectStages entry={entry} onOpen={() => void actions.open(project.id)} />
      <div className="flex min-h-[22px] items-center gap-2 text-[12.5px] text-text-secondary">
        <GitBranch className="size-3.5 shrink-0 text-text-muted" aria-hidden />
        <span className="truncate" title={git.currentBranch}>
          {git.hasGit ? (git.currentBranch ?? "—") : t("projects.hub.git.absent")}
        </span>
        {git.hasGit && !git.isClean ? (
          <span className="shrink-0 text-status-amber tabular-nums">
            {t("projects.changes", { count: git.dirtyChangeCount })}
          </span>
        ) : null}
        <span className="ml-auto flex shrink-0 gap-1.5" title={stacks.join(", ")}>
          {stacks.slice(0, MOST_STACKS).map((name) => (
            <span
              key={name}
              className="rounded-md border border-border-hairline px-1.5 py-0.5 text-xs"
            >
              {name}
            </span>
          ))}
        </span>
      </div>
      <footer className="mt-auto flex items-center justify-end gap-1.5 border-t border-border-hairline pt-2.5">
        <CardMainAction projectId={project.id} actions={actions} />
        <ProjectMenu project={project} actions={actions} />
        <OpenProjectButton row={row} actions={actions} />
      </footer>
    </article>
  );
}
