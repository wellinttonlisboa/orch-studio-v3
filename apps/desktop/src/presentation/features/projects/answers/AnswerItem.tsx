import { useTranslation } from "react-i18next";
import { useCardJourney } from "@/application/useCases/board/useCardJourney";
import type { AttentionItem } from "@/domain/notifications/attentionItem";
import { lookOf } from "@/presentation/features/notifications/attentionLook";
import { ApprovalAnswer } from "@/presentation/features/projects/answers/ApprovalAnswer";
import { FailedRunAnswer } from "@/presentation/features/projects/answers/FailedRunAnswer";
import { GateAnswer } from "@/presentation/features/projects/answers/GateAnswer";
import { GoThere } from "@/presentation/features/projects/answers/GoThere";
import { QuestionAnswer } from "@/presentation/features/projects/answers/QuestionAnswer";
import { RequestAnswer } from "@/presentation/features/projects/answers/RequestAnswer";
import { useFormats } from "@/presentation/hooks/useFormats";
import { cn } from "@/presentation/lib/cn";

/** Those that are named by themselves, and not by their card. */
const OWN_NAME = ["blocking_question", "pending_approval", "rollout_validation"];

/** Something that waits, with the way to answer it. */
export function AnswerItem({ item }: { item: AttentionItem }) {
  const { t } = useTranslation();
  const { ago } = useFormats();
  const { icon: Icon, tone } = lookOf(item);
  const ownName = OWN_NAME.includes(item.kind);
  const card = useCardJourney(item.projectId, ownName ? item.cardId : null).data?.card;
  const kind = t(`settings.attention.kind.${item.kind}`, { defaultValue: item.kind });
  // The question itself is in the answer: here is what it is about.
  const asks = item.kind === "blocking_question";
  const title = asks ? (card?.title ?? kind) : item.title;
  const text = [title === kind ? null : kind, asks ? null : card?.title];
  return (
    <li className="space-y-3 p-4" aria-label={title}>
      <header className="flex items-start gap-3">
        <span className={cn("grid size-[30px] shrink-0 place-items-center rounded-[9px]", tone)}>
          <Icon className="size-4" aria-hidden />
        </span>
        <div className="min-w-0 flex-1">
          <h3 className="text-[13.5px] font-semibold">{title}</h3>
          <p className="truncate text-[12.5px] text-text-muted">
            {text.filter(Boolean).join(" · ")}
          </p>
        </div>
        <span className="shrink-0 pt-0.5 text-xs text-text-muted">{ago(item.createdAtUnixMs)}</span>
      </header>
      <Answer item={item} />
    </li>
  );
}

function Answer({ item }: { item: AttentionItem }) {
  const { projectId, cardId, subjectId } = item;
  if (subjectId && item.kind === "agent_request") {
    return <RequestAnswer item={item} runId={subjectId} />;
  }
  if (subjectId && cardId) {
    const about = { item, projectId, cardId, subjectId };
    switch (item.kind) {
      case "blocking_question":
        return <QuestionAnswer {...about} />;
      case "pending_approval":
        return <ApprovalAnswer {...about} />;
      case "blocked_gate":
        return <GateAnswer {...about} />;
      case "failed_run":
        return <FailedRunAnswer {...about} />;
    }
  }
  return <GoThere item={item} main />;
}
