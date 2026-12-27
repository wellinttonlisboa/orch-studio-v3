import { Check } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { AgentQuestion } from "@/domain/flow/flowTypes";
import { Pane } from "@/presentation/components/ui/pane";
import { cn } from "@/presentation/lib/cn";

type QuestionsPaneProps = {
  questions: AgentQuestion[];
  currentId: string | null;
  onGoTo: (questionId: string) => void;
};

/** Every question of the refinement and what was answered. */
export function QuestionsPane({ questions, currentId, onGoTo }: QuestionsPaneProps) {
  const { t } = useTranslation();
  if (questions.length === 0) {
    return null;
  }
  const done = questions.filter((question) => question.status === "answered").length;
  return (
    <Pane
      title={t("cardJourney.refinement.questions")}
      aside={t("cardJourney.pane.doneOf", { done, total: questions.length })}
      data-testid="refinement-questions-pane"
    >
      <ul className="-mx-1.5">
        {questions.map((question) => {
          const current = question.id === currentId;
          return (
            <li key={question.id}>
              <button
                type="button"
                aria-current={current ? "step" : undefined}
                className={cn(
                  "flex w-full items-start gap-2 rounded-md p-1.5 text-left hover:bg-surface-interactive/60",
                  current && "bg-surface-interactive",
                )}
                onClick={() => onGoTo(question.id)}
              >
                {question.status === "answered" ? (
                  <Check className="mt-0.5 size-3.5 shrink-0 text-status-emerald" aria-hidden />
                ) : (
                  <span
                    className={cn(
                      "m-[3px] mt-[5px] size-2 shrink-0 rounded-full bg-text-muted",
                      current && "bg-status-amber",
                    )}
                  />
                )}
                <span className="min-w-0">
                  <span
                    className={cn("block text-[13px] leading-[18px]", current && "font-semibold")}
                  >
                    {question.prompt}
                  </span>
                  {question.answer ? (
                    <span className="line-clamp-2 text-[12.5px] leading-[18px] text-text-secondary">
                      {question.answer}
                    </span>
                  ) : null}
                </span>
              </button>
            </li>
          );
        })}
      </ul>
    </Pane>
  );
}
