import { Check, ChevronLeft, ChevronRight, CornerDownLeft, Pencil } from "lucide-react";
import {
  type KeyboardEvent as ReactKeyboardEvent,
  type ReactNode,
  useEffect,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import type { AgentQuestion } from "@/domain/flow/flowTypes";
import { MarkdownText } from "@/presentation/components/common/MarkdownText";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Textarea } from "@/presentation/components/ui/textarea";
import { cn } from "@/presentation/lib/cn";

type QuestionWizardProps = {
  questions: AgentQuestion[];
  /** Question on screen. */
  currentId: string;
  saving: boolean;
  onGoTo: (questionId: string) => void;
  onAnswer: (questionId: string, answer: string) => void;
};

const OTHER = "other";

/** Place of the choice that the answer came from, or none when it was written. */
function pickOf(question: AgentQuestion): number | typeof OTHER {
  if (question.answer !== null) {
    const place = question.choices.findIndex((choice) => choice.label === question.answer);
    return place < 0 ? OTHER : place;
  }
  return question.choices.length > 0 ? 0 : OTHER;
}

/** Asks one question at a time. The agent puts the choice it recommends first. */
export function QuestionWizard(props: QuestionWizardProps) {
  const question = props.questions.find((own) => own.id === props.currentId);
  // Each question begins from its own answer.
  return question ? <Asked key={question.id} {...props} question={question} /> : null;
}

function Asked({
  questions,
  question,
  saving,
  onGoTo,
  onAnswer,
}: QuestionWizardProps & { question: AgentQuestion }) {
  const { t } = useTranslation();
  const [pick, setPick] = useState(() => pickOf(question));
  const [written, setWritten] = useState(
    pick === OTHER && question.answer !== null ? question.answer : "",
  );
  const place = questions.indexOf(question);
  const answered = questions.filter((own) => own.status === "answered").length;
  const answer = pick === OTHER ? written.trim() : (question.choices[pick]?.label ?? "");
  const total = questions.length;

  const submit = () => {
    if (answer && !saving) {
      onAnswer(question.id, answer);
    }
  };

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const target = event.target instanceof HTMLElement ? event.target : null;
      const writes = target?.closest("input, textarea, select, [contenteditable]");
      // A button or a link that has the focus keeps its own keys.
      const acts = target?.closest("button, a, [role=dialog]") && !target.closest("[role=radio]");
      if (writes || acts || event.metaKey || event.ctrlKey || event.altKey) {
        return;
      }
      if (event.key === "Enter") {
        event.preventDefault();
        submit();
      } else if (event.key === "0") {
        event.preventDefault();
        setPick(OTHER);
      } else if (question.choices[Number(event.key) - 1]) {
        setPick(Number(event.key) - 1);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  const onWriteKey = (event: ReactKeyboardEvent) => {
    if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) {
      event.preventDefault();
      submit();
    }
  };

  return (
    <section
      aria-label={t("cardJourney.refinement.questions")}
      data-testid="refinement-question"
      className="flex flex-col overflow-hidden rounded-[14px] border border-border-hairline bg-surface-elevated"
    >
      <header className="space-y-3 px-5.5 pt-4">
        <div className="flex justify-between text-[12.5px] text-text-secondary">
          <span>{t("cardJourney.refinement.position", { place: place + 1, total })}</span>
          <span>{t("cardJourney.refinement.answered", { done: answered, total })}</span>
        </div>
        <div className="flex flex-wrap gap-1.5">
          {questions.map((own, index) => (
            <button
              key={own.id}
              type="button"
              aria-label={t("cardJourney.refinement.goTo", { place: index + 1 })}
              aria-current={own.id === question.id ? "step" : undefined}
              className={cn(
                "grid size-7 place-items-center rounded-lg border border-border-subtle text-[12.5px] font-semibold text-text-secondary hover:text-text-primary",
                own.status === "answered" &&
                  "border-status-emerald/30 bg-status-emerald/12 text-status-emerald",
                own.id === question.id &&
                  "border-transparent bg-primary bg-(image:--cta-gradient) text-primary-foreground ring-3 ring-accent-brand/20 hover:text-primary-foreground",
              )}
              onClick={() => onGoTo(own.id)}
            >
              {own.status === "answered" && own.id !== question.id ? (
                <Check className="size-3.5" aria-hidden />
              ) : (
                index + 1
              )}
            </button>
          ))}
        </div>
        <div className="-mx-5.5 h-[3px] bg-surface-interactive">
          <div
            className="h-full bg-status-amber transition-[width] duration-motion-slow"
            style={{ width: `${(answered / total) * 100}%` }}
          />
        </div>
      </header>

      <div className="space-y-3.5 px-5.5 pt-5 pb-4.5">
        <MarkdownText text={question.prompt} className="text-[17px] leading-[25px] font-semibold" />
        <div
          role="radiogroup"
          aria-label={t("cardJourney.refinement.choices")}
          className="space-y-2"
        >
          {question.choices.map((choice, index) => (
            <Choice
              key={choice.id}
              mark={index + 1}
              picked={pick === index}
              onPick={() => setPick(index)}
              testId={`refinement-option-${choice.id}`}
            >
              <MarkdownText text={choice.label} />
              {index === 0 ? (
                <Badge variant="warning">{t("cardJourney.refinement.suggested")}</Badge>
              ) : null}
            </Choice>
          ))}
          <Choice
            mark={<Pencil className="size-3" aria-hidden />}
            picked={pick === OTHER}
            onPick={() => setPick(OTHER)}
            testId="refinement-option-other"
          >
            {t(
              question.choices.length > 0
                ? "cardJourney.refinement.other"
                : "cardJourney.refinement.write",
            )}
          </Choice>
          {pick === OTHER ? (
            <Textarea
              autoFocus
              value={written}
              rows={3}
              aria-label={t("cardJourney.refinement.write")}
              placeholder={t("cardJourney.refinement.answerPlaceholder")}
              data-testid="refinement-written-answer"
              onChange={(event) => setWritten(event.target.value)}
              onKeyDown={onWriteKey}
            />
          ) : null}
        </div>
      </div>

      <footer className="flex items-center gap-2.5 border-t border-border-hairline bg-surface-docked px-5.5 py-3">
        <Button
          size="sm"
          variant="outline"
          disabled={place === 0}
          onClick={() => onGoTo(questions[place - 1]?.id ?? question.id)}
        >
          <ChevronLeft aria-hidden />
          {t("cardJourney.refinement.back")}
        </Button>
        <span className="flex-1 truncate text-center text-[12.5px] text-text-secondary">
          {question.choices.length > 0
            ? t("cardJourney.refinement.keys", { last: question.choices.length })
            : null}
        </span>
        {question.status === "answered" && place < total - 1 && answer === question.answer ? (
          <Button size="sm" onClick={() => onGoTo(questions[place + 1]?.id ?? question.id)}>
            {t("cardJourney.refinement.next")}
            <ChevronRight aria-hidden />
          </Button>
        ) : (
          <Button
            size="sm"
            data-testid="refinement-submit-answer"
            disabled={!answer || saving}
            onClick={submit}
          >
            {t(
              question.status === "answered"
                ? "cardJourney.refinement.change"
                : "cardJourney.refinement.submitAnswer",
            )}
            <CornerDownLeft aria-hidden />
          </Button>
        )}
      </footer>
    </section>
  );
}

function Choice({
  mark,
  picked,
  onPick,
  testId,
  children,
}: {
  mark: ReactNode;
  picked: boolean;
  onPick: () => void;
  testId: string;
  children: ReactNode;
}) {
  return (
    // biome-ignore lint/a11y/useSemanticElements: the whole box is the choice, with its text inside
    <button
      type="button"
      role="radio"
      aria-checked={picked}
      data-testid={testId}
      className={cn(
        "flex w-full items-center gap-3 rounded-xl border border-border-subtle bg-surface-canvas/40 p-3 text-left text-sm text-text-secondary transition-colors duration-motion-fast hover:border-accent-brand/60 hover:text-text-primary",
        picked &&
          "border-accent-brand bg-linear-to-r from-accent-brand/20 to-accent-brand/8 text-text-primary ring-3 ring-accent-brand/15",
      )}
      onClick={onPick}
    >
      <span
        className={cn(
          "grid h-[22px] min-w-[22px] place-items-center rounded-md border border-border-subtle text-xs font-semibold",
          picked && "border-accent-brand",
        )}
      >
        {mark}
      </span>
      <span className="flex min-w-0 flex-1 items-center justify-between gap-3">{children}</span>
    </button>
  );
}
