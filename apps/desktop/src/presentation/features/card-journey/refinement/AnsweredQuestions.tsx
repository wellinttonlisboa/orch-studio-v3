import { Check } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { AgentQuestion } from "@/domain/flow/flowTypes";
import { MarkdownText } from "@/presentation/components/common/MarkdownText";
import { Button } from "@/presentation/components/ui/button";

type AnsweredQuestionsProps = {
  questions: AgentQuestion[];
  onChange: (questionId: string) => void;
};

/** What the person answered, to check before the agent uses it. */
export function AnsweredQuestions({ questions, onChange }: AnsweredQuestionsProps) {
  const { t } = useTranslation();
  return (
    <section
      className="overflow-hidden rounded-[14px] border border-border-hairline bg-surface-elevated"
      data-testid="refinement-answers"
    >
      <h2 className="px-4.5 py-3 text-sm font-semibold">
        {t("cardJourney.refinement.yourAnswers")}
      </h2>
      <ul>
        {questions.map((question) => (
          <li
            key={question.id}
            className="flex items-start gap-3 border-t border-border-hairline px-4.5 py-3"
          >
            <Check className="mt-0.5 size-[15px] shrink-0 text-status-emerald" aria-hidden />
            <div className="min-w-0 flex-1">
              <MarkdownText text={question.prompt} className="text-[13px] text-text-secondary" />
              <MarkdownText text={question.answer ?? ""} className="text-sm font-semibold" />
            </div>
            <Button size="sm" variant="ghost" onClick={() => onChange(question.id)}>
              {t("cardJourney.refinement.change")}
            </Button>
          </li>
        ))}
      </ul>
    </section>
  );
}
