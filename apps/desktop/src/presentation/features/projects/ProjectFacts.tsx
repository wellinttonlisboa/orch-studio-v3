import { GitBranch } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";

/** Work of a project in numbers, and where its folder stands in Git. */
export function ProjectFacts({ entry }: { entry: ProjectHubEntry }) {
  const { t } = useTranslation();
  const { git, counts } = entry;
  return (
    <p className="flex min-w-0 flex-wrap items-center gap-x-4 gap-y-1 text-[13px] text-text-secondary tabular-nums">
      <span>{t("projects.cardsInProgress", { count: counts.activeCards })}</span>
      <span className="flex min-w-0 items-center gap-1.5">
        <GitBranch className="size-3.5 shrink-0 text-text-muted" aria-hidden />
        <span className="truncate">
          {git.hasGit ? (git.currentBranch ?? "—") : t("projects.hub.git.absent")}
        </span>
      </span>
      {git.hasGit && !git.isClean ? (
        <span>{t("projects.changes", { count: git.dirtyChangeCount })}</span>
      ) : null}
    </p>
  );
}
