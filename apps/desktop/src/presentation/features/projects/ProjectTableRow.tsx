import { GitBranch, Pin } from "lucide-react";
import { useTranslation } from "react-i18next";
import { iconOf } from "@/domain/project/projectIcon";
import { openedAtOf } from "@/domain/project/projectOrder";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { OpenProjectButton } from "@/presentation/features/projects/OpenProjectButton";
import { ProjectHealth } from "@/presentation/features/projects/ProjectHealth";
import type { ProjectItemProps } from "@/presentation/features/projects/ProjectHubCard";
import { ProjectMenu } from "@/presentation/features/projects/ProjectMenu";
import { ProjectNow } from "@/presentation/features/projects/ProjectNow";
import { ProjectStages } from "@/presentation/features/projects/ProjectStages";
import { useFormats } from "@/presentation/hooks/useFormats";
import { cn } from "@/presentation/lib/cn";

/** A project in the list. */
export function ProjectTableRow({ row, active, actions }: ProjectItemProps) {
  const { t } = useTranslation();
  const { ago } = useFormats();
  const { project, entry } = row;
  const { git } = entry;
  const openedAt = openedAtOf(row);
  const check = () => actions.check(project.id);
  return (
    <tr
      className="h-[58px] border-t border-border-hairline"
      aria-label={project.displayName}
      data-testid="catalog-project-row"
    >
      <td className={cn("pr-4 pl-3.5", active && "shadow-[inset_3px_0_0_var(--accent-brand)]")}>
        <div className="flex min-w-0 items-center gap-3">
          <ProjectTile icon={iconOf(project)} className="size-8" />
          <div className="grid min-w-0">
            <h3 className="flex items-center gap-1.5 text-[13.5px] font-semibold">
              <span className="truncate">{project.displayName}</span>
              {project.favorite ? (
                <Pin className="size-3 shrink-0 text-accent-brand-bright" aria-hidden />
              ) : null}
            </h3>
            <p className="truncate text-xs text-text-muted" title={entry.path}>
              {entry.shortPath}
            </p>
          </div>
        </div>
      </td>
      <td className="pr-4">
        <ProjectHealth entry={entry} onOpen={check} />
      </td>
      <td className="max-w-0 pr-4">
        <ProjectNow row={row} short onCheck={check} />
      </td>
      <td className="pr-4">
        <ProjectStages entry={entry} short onOpen={() => void actions.open(project.id)} />
      </td>
      <td className="hidden max-w-0 pr-4 text-[12.5px] text-text-secondary xl:table-cell">
        <p className="flex items-center gap-1.5">
          <GitBranch className="size-3.5 shrink-0 text-text-muted" aria-hidden />
          <span className="truncate" title={git.currentBranch}>
            {git.hasGit ? (git.currentBranch ?? "—") : t("projects.hub.git.absent")}
          </span>
        </p>
        {git.hasGit && !git.isClean ? (
          <p className="truncate pl-5 text-status-amber tabular-nums">
            {t("projects.changes", { count: git.dirtyChangeCount })}
          </p>
        ) : null}
      </td>
      <td
        className="hidden max-w-0 truncate pr-4 text-[12.5px] text-text-secondary xl:table-cell"
        title={entry.stacks.join(", ")}
      >
        {entry.stacks.join(", ")}
      </td>
      <td className="hidden pr-4 text-[12.5px] whitespace-nowrap text-text-muted md:table-cell">
        {openedAt > 0 ? ago(openedAt) : null}
      </td>
      <td className="pr-2.5">
        <div className="flex items-center justify-end gap-1">
          <OpenProjectButton row={row} actions={actions} />
          <ProjectMenu project={project} actions={actions} />
        </div>
      </td>
    </tr>
  );
}
