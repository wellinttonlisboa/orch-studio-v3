import { useTranslation } from "react-i18next";
import { useCardJourney } from "@/application/useCases/board/useCardJourney";
import { useApproveCardGate } from "@/application/useCases/cardOrchestration/useApproveCardGate";
import { documentGate, gateNameKey } from "@/domain/board/humanGate";
import { Button } from "@/presentation/components/ui/button";
import type { AnswerProps } from "@/presentation/features/projects/answers/answerProps";
import { GoThere } from "@/presentation/features/projects/answers/GoThere";

/** A document that the work waits for the approval of. */
export function GateAnswer({ item, projectId, cardId, subjectId }: AnswerProps) {
  const { t } = useTranslation();
  const approve = useApproveCardGate(projectId, cardId);
  const size = useCardJourney(projectId, cardId).data?.card.cardSize ?? "medium";
  const document = documentGate(subjectId);
  if (!document) {
    return <GoThere item={item} main />;
  }
  const gate = t(gateNameKey(document, size));
  return (
    <>
      <p className="text-[13px] text-text-secondary">{t("projects.answers.gate", { gate })}</p>
      <GoThere item={item}>
        <Button size="sm" disabled={approve.isPending} onClick={() => approve.mutate(document)}>
          {t("cardJourney.gate.approveNamed", { gate })}
        </Button>
      </GoThere>
    </>
  );
}
