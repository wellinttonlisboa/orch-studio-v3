import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { isIn, PROJECT_SITUATIONS, type ProjectSituation } from "@/domain/project/projectFilter";
import type { ProjectRow } from "@/domain/project/projectRow";
import { cn } from "@/presentation/lib/cn";

const DOT: Record<ProjectSituation, string> = {
  waiting: "bg-status-amber",
  working: "bg-status-blue",
  problems: "bg-status-amber",
  notPrepared: "bg-text-muted",
};

type ProjectSituationsProps = {
  rows: ProjectRow[];
  value: ProjectSituation | null;
  onChange: (situation: ProjectSituation | null) => void;
};

/** Shortcuts to the projects of a situation. One that no project is in does not show. */
export function ProjectSituations({ rows, value, onChange }: ProjectSituationsProps) {
  const { t } = useTranslation();
  return (
    <fieldset
      className="flex flex-wrap gap-2"
      aria-label={t("projects.situation.label")}
      data-testid="projects-situations"
    >
      <Pill picked={value === null} count={rows.length} onPick={() => onChange(null)}>
        {t("projects.situation.all")}
      </Pill>
      {PROJECT_SITUATIONS.map((own) => {
        const count = rows.filter((row) => isIn(row, own)).length;
        return count > 0 || value === own ? (
          <Pill
            key={own}
            picked={value === own}
            count={count}
            dot={DOT[own]}
            onPick={() => onChange(value === own ? null : own)}
          >
            {t(`projects.situation.${own}`)}
          </Pill>
        ) : null;
      })}
    </fieldset>
  );
}

type PillProps = {
  picked: boolean;
  count: number;
  dot?: string;
  onPick: () => void;
  children: ReactNode;
};

function Pill({ picked, count, dot, onPick, children }: PillProps) {
  return (
    <button
      type="button"
      aria-pressed={picked}
      className={cn(
        "flex h-[30px] items-center gap-2 rounded-full border border-border-hairline px-3 text-[13px] font-medium text-text-secondary transition-colors hover:text-text-primary",
        picked && "border-border-subtle bg-surface-interactive font-semibold text-text-primary",
      )}
      onClick={onPick}
    >
      {dot ? <span className={cn("size-2 rounded-full", dot)} aria-hidden /> : null}
      {children}
      <span className="font-medium text-text-muted tabular-nums">{count}</span>
    </button>
  );
}
