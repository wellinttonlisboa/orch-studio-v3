import { useTranslation } from "react-i18next";
import { useRunOutput } from "@/application/useCases/agentRun/useRunOutput";
import { useStartCardRun } from "@/application/useCases/cardOrchestration/useStartCardRun";
import { NO_CHOICE } from "@/domain/agentProfile/stageAgents";
import { Button } from "@/presentation/components/ui/button";
import type { AnswerProps } from "@/presentation/features/projects/answers/answerProps";
import { GoThere } from "@/presentation/features/projects/answers/GoThere";

/** Why an agent did not finish, and the way to try again. */
export function FailedRunAnswer({ item, projectId, cardId, subjectId }: AnswerProps) {
  const { t } = useTranslation();
  const failure = useRunOutput(projectId, subjectId).data?.failure;
  const start = useStartCardRun(projectId, cardId);
  return (
    <>
      {failure ? (
        <p className="text-[13px] text-text-secondary">
          {t([`errors.${failure.code}`, "errors.unexpected"], { subject: failure.subject })}
        </p>
      ) : null}
      <GoThere item={item}>
        <Button size="sm" disabled={start.isPending} onClick={() => start.mutate(NO_CHOICE)}>
          {t("projects.answers.again")}
        </Button>
      </GoThere>
    </>
  );
}
