import { RefreshCw } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useCardIssue } from "@/application/useCases/issue/useCardIssue";
import { useDecideIssueChange } from "@/application/useCases/issue/useDecideIssueChange";
import { Button } from "@/presentation/components/ui/button";
import { Notice } from "@/presentation/components/ui/notice";
import { IssueChangeDialog } from "@/presentation/features/card-journey/IssueChangeDialog";

type CardIssueChangeProps = { projectId: string; cardId: string };

/** The issue of the card changed: the card stays as it is until the person decides. */
export function CardIssueChange({ projectId, cardId }: CardIssueChangeProps) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const issue = useCardIssue(projectId, cardId).data;
  const decide = useDecideIssueChange(projectId, cardId);
  if (!issue?.change) {
    return null;
  }
  const { change } = issue;
  const onDecide = (take: boolean) => decide.mutate(take, { onSuccess: () => setOpen(false) });
  const words = change.titleBefore !== null || change.descriptionBefore !== null;
  return (
    <>
      <Notice
        icon={RefreshCw}
        tone="you"
        role="status"
        className="mx-3.5 mt-3"
        data-testid="card-issue-change"
        title={t("issues.change.title", { number: issue.number })}
        actions={
          <>
            <Button
              type="button"
              size="sm"
              variant="ghost"
              disabled={decide.isPending}
              onClick={() => onDecide(false)}
            >
              {t("issues.change.leave")}
            </Button>
            <Button type="button" size="sm" variant="outline" onClick={() => setOpen(true)}>
              {t("issues.change.see")}
            </Button>
          </>
        }
      >
        {words
          ? t("issues.change.words")
          : t("issues.change.comments", { count: change.newComments.length })}
      </Notice>
      {open ? (
        <IssueChangeDialog
          issue={issue}
          change={change}
          busy={decide.isPending}
          onDecide={onDecide}
          onClose={() => setOpen(false)}
        />
      ) : null}
    </>
  );
}
