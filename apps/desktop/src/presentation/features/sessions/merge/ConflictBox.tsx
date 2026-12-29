import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { ConflictStanding } from "@/domain/agentSession/copyMerge";
import { Badge } from "@/presentation/components/ui/badge";

type ConflictBoxProps = {
  title: string;
  detail?: string;
  standing: ConflictStanding;
  /** Whether the agent looks at it now. */
  working: boolean;
  children: ReactNode;
};

/** Something to decide, and where it stands. */
export function ConflictBox({ title, detail, standing, working, children }: ConflictBoxProps) {
  const { t } = useTranslation();
  const { answer, proposal, asked } = standing;
  const [variant, state] = answer
    ? (["success", "decided"] as const)
    : working && asked && !proposal
      ? (["info", "working"] as const)
      : proposal
        ? (["warning", "toCheck"] as const)
        : (["warning", "open"] as const);
  return (
    <article
      aria-label={title}
      className="flex flex-col gap-3 rounded-xl border border-border-hairline bg-surface-elevated px-4 py-3.5"
    >
      <div className="flex items-center gap-2.5">
        <h3 className="min-w-0 flex-1 text-sm font-semibold">
          {title}
          {detail ? (
            <span className="pl-2 text-[13px] font-normal text-text-muted">{detail}</span>
          ) : null}
        </h3>
        <Badge variant={variant}>{t(`sessions.merge.state.${state}`)}</Badge>
      </div>
      {children}
    </article>
  );
}
