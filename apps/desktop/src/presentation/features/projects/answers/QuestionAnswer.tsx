import { useTranslation } from "react-i18next";
import { useAnswerCardAgentQuestion } from "@/application/useCases/flow/useAnswerCardAgentQuestion";
import { useCardAgentQuestions } from "@/application/useCases/flow/useCardAgentQuestions";
import { AskedQuestions } from "@/presentation/components/agent-run/AskedQuestions";
import type { AnswerProps } from "@/presentation/features/projects/answers/answerProps";
import { GoThere } from "@/presentation/features/projects/answers/GoThere";

/** A question of the refinement, with its choices. */
export function QuestionAnswer({ item, projectId, cardId, subjectId }: AnswerProps) {
  const { t } = useTranslation();
  const questions = useCardAgentQuestions(projectId, cardId);
  const answer = useAnswerCardAgentQuestion(projectId, cardId);
  const question = questions.data?.find((own) => own.id === subjectId);
  if (!question) {
    return questions.isPending ? (
      <p className="text-[13px]">{t("state.loading")}</p>
    ) : (
      <GoThere item={item} main />
    );
  }
  const asked = {
    id: question.id,
    text: question.prompt,
    options: question.choices.map(({ label }) => ({ label, description: "" })),
    picksMany: false,
  };
  return (
    <AskedQuestions
      questions={[asked]}
      busy={answer.isPending}
      onAnswer={([own]) =>
        answer.mutate({ questionId: question.id, answer: own?.words.join("\n") ?? "" })
      }
      beside={<GoThere item={item} />}
    />
  );
}
