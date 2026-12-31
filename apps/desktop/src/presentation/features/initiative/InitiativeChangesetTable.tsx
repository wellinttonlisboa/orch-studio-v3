import { CircleCheck, GitPullRequest } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { Initiative } from "@/domain/initiative/initiative";
import type { Project } from "@/domain/project/project";
import { iconOf } from "@/domain/project/projectIcon";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { cn } from "@/presentation/lib/cn";

/** Linked Draft PRs in merge order. */
export function InitiativeChangesetTable({
  initiative,
  projects,
}: {
  initiative: Initiative;
  projects: Project[];
}) {
  const { t } = useTranslation();
  const drafts = initiative.changeset.filter((own) => own.pullRequest).length;
  return (
    <section
      className="rounded-xl border border-border-hairline bg-surface-elevated"
      data-testid="initiative-changeset"
    >
      <header className="flex items-center justify-between px-4 py-2">
        <p className="flex items-center gap-2 text-sm font-semibold">
          {t("initiative.changeset.title")}
          <span className="rounded-md bg-surface-canvas px-1.5 py-0.5 text-[11px] font-medium text-text-muted">
            {t("initiative.changeset.drafts", { count: drafts })}
          </span>
        </p>
        <p className="text-[11px] text-text-muted">{t("initiative.changeset.mergeHint")}</p>
      </header>
      <table className="w-full text-left text-[12px]">
        <thead className="text-[11px] text-text-muted">
          <tr className="border-t border-border-hairline">
            <th className="px-4 py-1.5 font-medium">{t("initiative.changeset.order")}</th>
            <th className="px-4 py-1.5 font-medium">{t("initiative.changeset.repo")}</th>
            <th className="px-4 py-1.5 font-medium">{t("initiative.changeset.checks")}</th>
            <th className="px-4 py-1.5 font-medium">{t("initiative.changeset.changes")}</th>
            <th className="px-4 py-1.5 font-medium">{t("initiative.changeset.condition")}</th>
          </tr>
        </thead>
        <tbody>
          {initiative.changeset.map((entry) => {
            const project = projects.find((own) => own.id === entry.projectId);
            return (
              <tr key={entry.projectId} className="border-t border-border-hairline">
                <td className="px-4 py-1.5">
                  <span
                    className={cn(
                      "grid size-5 place-items-center rounded-full text-[11px] font-medium",
                      entry.order === 1
                        ? "bg-[#dcfce7] text-status-emerald"
                        : "bg-accent-muted text-accent-brand-bright",
                    )}
                  >
                    {entry.order}
                  </span>
                </td>
                <td className="px-4 py-1.5">
                  <span className="flex flex-wrap items-center gap-2">
                    <span className="inline-flex items-center gap-1.5 rounded-md border border-border-hairline px-1.5 py-0.5 font-medium">
                      {project ? (
                        <ProjectTile
                          icon={iconOf(project)}
                          size="sm"
                          className="size-[18px] rounded-[5px] text-[8.5px]"
                        />
                      ) : null}
                      {project?.displayName ?? entry.projectId}
                    </span>
                    {entry.pullRequest ? (
                      <span className="inline-flex items-center gap-1 font-semibold">
                        <GitPullRequest className="size-3.5" aria-hidden />
                        {entry.pullRequest}
                      </span>
                    ) : (
                      <span className="text-text-muted">{t("initiative.changeset.pending")}</span>
                    )}
                    <span className="text-text-muted">{entry.title}</span>
                  </span>
                </td>
                <td className="px-4 py-1.5">
                  {entry.pullRequest ? (
                    <span
                      className={cn(
                        "inline-flex items-center gap-1",
                        entry.checks === "passed" ? "text-status-emerald" : "text-status-blue",
                      )}
                    >
                      {entry.checks === "passed" ? (
                        <CircleCheck className="size-3.5" aria-hidden />
                      ) : (
                        <span className="size-1.5 rounded-full bg-status-blue" aria-hidden />
                      )}
                      {t(
                        `initiative.changeset.check.${entry.checks === "passed" ? "passed" : "running"}`,
                      )}
                    </span>
                  ) : (
                    <span className="text-text-muted">{t("initiative.changeset.notCreated")}</span>
                  )}
                </td>
                <td className="px-4 py-1.5 tabular-nums">
                  {entry.pullRequest ? (
                    <span>
                      <span className="text-status-emerald">+{entry.additions}</span>{" "}
                      <span className="text-status-rose">−{entry.deletions}</span>
                    </span>
                  ) : (
                    t("initiative.changeset.none")
                  )}
                </td>
                <td className="px-4 py-1.5 text-text-muted">
                  {entry.mergeAfter
                    ? t("initiative.changeset.after", { pull: entry.mergeAfter })
                    : t("initiative.changeset.first")}
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </section>
  );
}
