import { useTranslation } from "react-i18next";
import { useDecideCardApproval } from "@/application/useCases/flow/useDecideCardApproval";
import { Button } from "@/presentation/components/ui/button";
import type { AnswerProps } from "@/presentation/features/projects/answers/answerProps";
import { GoThere } from "@/presentation/features/projects/answers/GoThere";

/** Something that a card asked permission for. */
export function ApprovalAnswer({ item, projectId, cardId, subjectId }: AnswerProps) {
  const { t } = useTranslation();
  const decide = useDecideCardApproval(projectId, cardId);
  return (
    <GoThere item={item}>
      <Button
        size="sm"
        variant="docked"
        disabled={decide.isPending}
        onClick={() => decide.mutate({ approvalId: subjectId, decision: "deny" })}
      >
        {t("cardJourney.request.deny")}
      </Button>
      <Button
        size="sm"
        disabled={decide.isPending}
        onClick={() => decide.mutate({ approvalId: subjectId, decision: "approve" })}
      >
        {t("cardJourney.gate.approve")}
      </Button>
    </GoThere>
  );
}
