import { Link } from "@tanstack/react-router";
import { Check, Kanban, Plus } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { IssueSummary } from "@/domain/issue/issue";
import { Button } from "@/presentation/components/ui/button";
import { useTurnIntoCard } from "@/presentation/features/issues/useTurnIntoCard";

type IssueCardActionProps = {
  projectId: string;
  issue: IssueSummary;
  /** Whether this is what the person most likely does here. */
  main?: boolean;
};

/** Turns the issue into a card or, when it already is one, leads to it. */
export function IssueCardAction({ projectId, issue, main }: IssueCardActionProps) {
  const { t } = useTranslation();
  const { turn, busy } = useTurnIntoCard(projectId);
  if (issue.card) {
    const done = issue.card.stage === "done";
    return (
      <Link
        to="/board/$cardId"
        params={{ cardId: issue.card.id }}
        className={`inline-flex items-center gap-1.5 align-middle text-[13px] whitespace-nowrap hover:underline ${done ? "text-status-emerald" : "text-accent-brand-bright"}`}
      >
        {done ? (
          <Check className="size-3.5" aria-hidden />
        ) : (
          <Kanban className="size-3.5" aria-hidden />
        )}
        {done
          ? t("issues.card.done")
          : t("issues.card.at", { stage: t(`cardStage.${issue.card.stage}`) })}
      </Link>
    );
  }
  return (
    <Button
      type="button"
      size="sm"
      variant={main ? "default" : "outline"}
      className={main ? undefined : "h-7"}
      disabled={busy}
      aria-label={t("issues.card.turnOf", { number: issue.number })}
      data-testid={main ? "issue-details-turn" : `issue-${issue.number}-turn`}
      onClick={() => turn(issue)}
    >
      {main ? <Plus aria-hidden /> : null}
      {t("issues.card.turn")}
    </Button>
  );
}
