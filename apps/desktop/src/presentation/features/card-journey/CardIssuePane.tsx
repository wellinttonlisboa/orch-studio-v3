import { useTranslation } from "react-i18next";
import { useCardIssue } from "@/application/useCases/issue/useCardIssue";
import { IssueStateMark } from "@/presentation/components/common/IssueStateMark";
import { OpenPageButton } from "@/presentation/components/common/OpenPageButton";
import { Pane } from "@/presentation/components/ui/pane";

type CardIssuePaneProps = { projectId: string; cardId: string };

/** The issue that the card came from. Nothing for a card that was written here. */
export function CardIssuePane({ projectId, cardId }: CardIssuePaneProps) {
  const { t } = useTranslation();
  const issue = useCardIssue(projectId, cardId).data;
  if (!issue) {
    return null;
  }
  const { unread } = issue;
  return (
    <Pane title={t("cardJourney.pane.issue")} aside={`#${issue.number}`} data-testid="card-issue">
      <div className="space-y-2 text-[13px]">
        {issue.title ? <p className="font-medium break-words">{issue.title}</p> : null}
        {unread ? (
          <p className="text-text-secondary">
            {t([`errors.${unread.code}`, "errors.unexpected"], { subject: unread.subject })}
          </p>
        ) : null}
        <div className="flex flex-wrap items-center justify-between gap-2">
          {issue.state ? <IssueStateMark state={issue.state} /> : null}
          <OpenPageButton page={issue.page} label={t("issues.openThere")} />
        </div>
      </div>
    </Pane>
  );
}
