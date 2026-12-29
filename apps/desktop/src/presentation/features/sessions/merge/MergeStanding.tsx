import { Check, GitMerge, TriangleAlert } from "lucide-react";
import { useTranslation } from "react-i18next";
import {
  type CopyMerge,
  changedMeanwhile,
  conflictIds,
  standingOf,
  toCheck,
} from "@/domain/agentSession/copyMerge";
import { Button } from "@/presentation/components/ui/button";
import { Notice } from "@/presentation/components/ui/notice";

type MergeStandingProps = {
  merge: CopyMerge;
  cliName: string;
  /** Whether the agent looks at the conflicts now. */
  working: boolean;
  onSee: () => void;
  onStop: () => void;
  onAcceptAll: (ids: string[]) => void;
  onAskAgain: () => void;
};

/** What the agent did about the conflicts, and what changed in the meantime. */
export function MergeStanding({
  merge,
  cliName,
  working,
  onSee,
  onStop,
  onAcceptAll,
  onAskAgain,
}: MergeStandingProps) {
  const { t } = useTranslation();
  const { asked } = merge.work;
  if (working) {
    return (
      <Notice
        icon={GitMerge}
        tone="next"
        role="status"
        title={t("sessions.merge.working", { agent: cliName, count: asked.length })}
        actions={
          <>
            <Button size="sm" variant="outline" onClick={onSee}>
              {t("sessions.merge.see")}
            </Button>
            <Button size="sm" variant="outline" onClick={onStop}>
              {t("sessions.stop")}
            </Button>
          </>
        }
      >
        {t("sessions.merge.workingText")}
      </Notice>
    );
  }
  const waiting = toCheck(merge);
  const unanswered = merge.conflicts.flatMap(conflictIds).filter((id) => {
    const own = standingOf(merge.work, id);
    return own.asked && !own.proposal && !own.answer;
  });
  return (
    <>
      {changedMeanwhile(merge) ? (
        <Notice icon={TriangleAlert} tone="you" title={t("sessions.merge.changed")}>
          {t("sessions.merge.changedText")}
        </Notice>
      ) : null}
      {waiting.length > 0 ? (
        <Notice
          icon={Check}
          tone="next"
          title={t("sessions.merge.proposed", { agent: cliName, count: waiting.length })}
          actions={
            <>
              <Button size="sm" variant="outline" onClick={() => onAcceptAll(waiting)}>
                {t("sessions.merge.acceptAll")}
              </Button>
              <Button size="sm" variant="outline" onClick={onAskAgain}>
                {t("sessions.merge.askAgain")}
              </Button>
            </>
          }
        >
          {t("sessions.merge.proposedText")}
        </Notice>
      ) : null}
      {unanswered.length > 0 ? (
        <Notice
          icon={TriangleAlert}
          tone="you"
          title={t("sessions.merge.unanswered", { agent: cliName, count: unanswered.length })}
          actions={
            <Button size="sm" variant="outline" onClick={onSee}>
              {t("sessions.merge.see")}
            </Button>
          }
        >
          {t("sessions.merge.unansweredText")}
        </Notice>
      ) : null}
    </>
  );
}
