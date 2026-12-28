import { useTranslation } from "react-i18next";
import { useApproveCardGate } from "@/application/useCases/cardOrchestration/useApproveCardGate";
import { JOURNEY_HUMAN_GATES } from "@/domain/board/humanGate";
import { Button } from "@/presentation/components/ui/button";
import type { AnswerProps } from "@/presentation/features/projects/answers/answerProps";
import { GoThere } from "@/presentation/features/projects/answers/GoThere";

/** A document that the work waits for the approval of. */
export function GateAnswer({ item, projectId, cardId, subjectId }: AnswerProps) {
  const { t } = useTranslation();
  const approve = useApproveCardGate(projectId, cardId);
  if (!JOURNEY_HUMAN_GATES.some((gate) => gate === subjectId)) {
    return <GoThere item={item} main />;
  }
  const gate = t(`cardJourney.gate.${subjectId}`);
  return (
    <>
      <p className="text-[13px] text-text-secondary">{t("projects.answers.gate", { gate })}</p>
      <GoThere item={item}>
        <Button size="sm" disabled={approve.isPending} onClick={() => approve.mutate(subjectId)}>
          {t("cardJourney.gate.approveNamed", { gate })}
        </Button>
      </GoThere>
    </>
  );
}
