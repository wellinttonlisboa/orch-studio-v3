import { useTranslation } from "react-i18next";
import type { Initiative } from "@/domain/initiative/initiative";
import type { Project } from "@/domain/project/project";
import { iconOf } from "@/domain/project/projectIcon";
import { ProjectTile } from "@/presentation/components/ui/project-tile";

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
      <header className="flex items-center justify-between px-4 py-3">
        <p className="text-sm font-semibold">
          {t("initiative.changeset.title")}{" "}
          <span className="font-normal text-text-muted">
            {t("initiative.changeset.drafts", { count: drafts })}
          </span>
        </p>
        <p className="text-[11px] text-text-muted">{t("initiative.changeset.mergeHint")}</p>
      </header>
      <table className="w-full text-left text-[12px]">
        <thead className="text-[11px] text-text-muted">
          <tr className="border-t border-border-hairline">
            <th className="px-4 py-2 font-medium">{t("initiative.changeset.order")}</th>
            <th className="px-4 py-2 font-medium">{t("initiative.changeset.repo")}</th>
            <th className="px-4 py-2 font-medium">{t("initiative.changeset.checks")}</th>
            <th className="px-4 py-2 font-medium">{t("initiative.changeset.changes")}</th>
            <th className="px-4 py-2 font-medium">{t("initiative.changeset.condition")}</th>
          </tr>
        </thead>
        <tbody>
          {initiative.changeset.map((entry) => {
            const project = projects.find((own) => own.id === entry.projectId);
            return (
              <tr key={entry.projectId} className="border-t border-border-hairline">
                <td className="px-4 py-2">
                  <span className="grid size-5 place-items-center rounded-full bg-accent-muted text-[11px] text-accent-brand-bright">
                    {entry.order}
                  </span>
                </td>
                <td className="px-4 py-2">
                  <span className="flex items-center gap-1.5">
                    {project ? (
                      <ProjectTile
                        icon={iconOf(project)}
                        size="sm"
                        className="size-[18px] rounded-[5px] text-[8.5px]"
                      />
                    ) : null}
                    <span className="font-medium">{project?.displayName ?? entry.projectId}</span>
                    <span className="text-text-muted">
                      {entry.pullRequest ?? t("initiative.changeset.pending")}
                    </span>
                    <span>{entry.title}</span>
                  </span>
                </td>
                <td className="px-4 py-2 text-text-muted">
                  {entry.pullRequest
                    ? t(
                        `initiative.changeset.check.${entry.checks === "passed" ? "passed" : "running"}`,
                      )
                    : t("initiative.changeset.notCreated")}
                </td>
                <td className="px-4 py-2 tabular-nums">
                  {entry.pullRequest
                    ? t("initiative.changeset.lines", {
                        additions: entry.additions,
                        deletions: entry.deletions,
                      })
                    : t("initiative.changeset.none")}
                </td>
                <td className="px-4 py-2 text-text-muted">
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
