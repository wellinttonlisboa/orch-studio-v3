import { type FormEvent, type ReactNode, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import type { AskedQuestion, QuestionAnswer } from "@/domain/agentRun/agentRun";
import { MarkdownText } from "@/presentation/components/common/MarkdownText";
import { Button } from "@/presentation/components/ui/button";
import { Choice } from "@/presentation/components/ui/choice";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";

type AskedQuestionsProps = {
  questions: AskedQuestion[];
  busy: boolean;
  onAnswer: (answers: QuestionAnswer[]) => void;
  /** Without it the person cannot leave the answer to the agent. */
  onLeave?: () => void;
  /** Another way to go on, at the end. */
  beside?: ReactNode;
};

/** Labels picked, and what the person wrote. */
type Draft = { picked: string[]; written: string };

const EMPTY: Draft = { picked: [], written: "" };

function wordsOf({ picked, written }: Draft): string[] {
  return [...picked, ...(written.trim() ? [written.trim()] : [])];
}

/** Questions of an agent, answered together. */
export function AskedQuestions({
  questions,
  busy,
  onAnswer,
  onLeave,
  beside,
}: AskedQuestionsProps) {
  const { t } = useTranslation();
  const [drafts, setDrafts] = useState<Record<string, Draft>>({});
  const answers = questions.map(({ id }) => ({
    questionId: id,
    words: wordsOf(drafts[id] ?? EMPTY),
  }));
  const ready = answers.every((answer) => answer.words.length > 0);
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (ready && !busy) {
      onAnswer(answers);
    }
  };
  return (
    <form className="space-y-4" onSubmit={submit}>
      {questions.map((question) => (
        <Question
          key={question.id}
          question={question}
          draft={drafts[question.id] ?? EMPTY}
          onChange={(draft) => setDrafts((all) => ({ ...all, [question.id]: draft }))}
        />
      ))}
      <div className="flex flex-wrap gap-2">
        <Button type="submit" size="sm" disabled={!ready || busy}>
          {t("cardJourney.request.answer")}
        </Button>
        {onLeave ? (
          <Button type="button" size="sm" variant="ghost" disabled={busy} onClick={onLeave}>
            {t("cardJourney.request.leaveToAgent")}
          </Button>
        ) : null}
        {beside}
      </div>
    </form>
  );
}

function Question({
  question,
  draft,
  onChange,
}: {
  question: AskedQuestion;
  draft: Draft;
  onChange: (draft: Draft) => void;
}) {
  const { t } = useTranslation();
  const field = useId();
  const { options, picksMany } = question;
  const pick = (label: string) => {
    if (!picksMany) {
      onChange({ picked: [label], written: "" });
      return;
    }
    const others = draft.picked.filter((own) => own !== label);
    const picked = others.length < draft.picked.length ? others : [...others, label];
    onChange({ ...draft, picked });
  };
  return (
    <div className="space-y-2">
      <MarkdownText text={question.text} className="text-sm font-medium" />
      {picksMany ? (
        <p className="text-xs text-text-muted">{t("cardJourney.request.picksMany")}</p>
      ) : null}
      {options.length > 0 ? (
        <div
          {...{ role: picksMany ? "group" : "radiogroup", "aria-label": question.text }}
          className="space-y-2"
        >
          {options.map((option, index) => (
            <Choice
              key={option.label}
              mark={index + 1}
              many={picksMany}
              picked={draft.picked.includes(option.label)}
              onPick={() => pick(option.label)}
            >
              <span className="min-w-0">
                <span className="block font-medium text-text-primary">{option.label}</span>
                {option.description ? (
                  <span className="block text-[13px]">{option.description}</span>
                ) : null}
              </span>
            </Choice>
          ))}
        </div>
      ) : null}
      <div className="space-y-1.5">
        {options.length > 0 ? (
          <Label htmlFor={field} className="text-[13px] font-normal text-text-secondary">
            {t("cardJourney.request.other")}
          </Label>
        ) : null}
        <Input
          id={field}
          value={draft.written}
          aria-label={options.length > 0 ? undefined : question.text}
          placeholder={t("cardJourney.request.write")}
          // One answer only: what is written takes the place of what was picked.
          onChange={(event) =>
            onChange({ picked: picksMany ? draft.picked : [], written: event.target.value })
          }
        />
      </div>
    </div>
  );
}
