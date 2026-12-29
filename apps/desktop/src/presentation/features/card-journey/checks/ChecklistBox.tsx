import { ListChecks } from "lucide-react";
import { useId } from "react";
import { useTranslation } from "react-i18next";
import { useCardChecks } from "@/application/useCases/cardOrchestration/useCardChecks";
import { useTickChecklistItem } from "@/application/useCases/cardOrchestration/useTickChecklistItem";
import { type ChecklistItem, openQuestions } from "@/domain/board/cardChecks";
import { Button } from "@/presentation/components/ui/button";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import { CheckInvite } from "@/presentation/features/card-journey/checks/CheckInvite";
import {
  type CheckRuns,
  RunCheckButton,
} from "@/presentation/features/card-journey/checks/RunCheckButton";
import { cn } from "@/presentation/lib/cn";

type ChecklistBoxProps = {
  projectId: string;
  cardId: string;
  runs: CheckRuns;
  /** Goes to the spec, to write what it misses. */
  onSolve: () => void;
};

/** Whether the requirements are complete and clear, for a person to say. */
export function ChecklistBox({ projectId, cardId, runs, onSolve }: ChecklistBoxProps) {
  const { t } = useTranslation();
  const checklist = useCardChecks(projectId, cardId).data?.checklist;
  if (!checklist) {
    return null;
  }
  if (checklist.length === 0) {
    return <CheckInvite check="checklist" runs={runs} />;
  }
  const open = openQuestions(checklist);
  return (
    <section
      className={cn(
        "rounded-xl border px-4 pt-3 pb-1",
        open > 0
          ? "border-status-amber/30 bg-status-amber/6"
          : "border-status-emerald/25 bg-status-emerald/6",
      )}
      aria-label={t("cardChecks.checklist.title")}
      data-testid="card-check-checklist"
    >
      <header className="flex items-center gap-3 pb-2.5">
        <ListChecks
          className={cn(
            "size-[18px] shrink-0",
            open > 0 ? "text-status-amber" : "text-status-emerald",
          )}
          aria-hidden
        />
        <div className="min-w-0 flex-1">
          <h3 className="text-sm font-semibold">{t("cardChecks.checklist.title")}</h3>
          <p className="text-[12.5px] text-text-secondary">
            {t("cardChecks.checklist.onlyYou", {
              done: checklist.length - open,
              total: checklist.length,
            })}
          </p>
        </div>
        <RunCheckButton check="checklist" runs={runs} again />
      </header>
      <ul>
        {checklist.map((item) => (
          <Question
            key={item.id}
            projectId={projectId}
            cardId={cardId}
            item={item}
            onSolve={onSolve}
          />
        ))}
      </ul>
    </section>
  );
}

type QuestionProps = {
  projectId: string;
  cardId: string;
  item: ChecklistItem;
  onSolve: () => void;
};

function Question({ projectId, cardId, item, onSolve }: QuestionProps) {
  const { t } = useTranslation();
  const id = useId();
  const tick = useTickChecklistItem(projectId, cardId);
  const missing = item.gap && !item.checked;
  return (
    <li className="flex items-start gap-3 border-t border-border-hairline py-2.5">
      <Checkbox
        id={id}
        className="mt-0.5"
        checked={item.checked}
        onCheckedChange={(checked) => tick.mutate({ itemId: item.id, checked: checked === true })}
      />
      <div className="min-w-0 flex-1">
        <label htmlFor={id} className="block cursor-pointer text-[13.5px] leading-[18px]">
          {item.text}
        </label>
        <p className="pt-0.5 text-[12.5px] text-text-muted">
          {missing ? t("cardChecks.checklist.gap") : item.about}
        </p>
      </div>
      {missing ? (
        <Button size="sm" variant="outline" onClick={onSolve}>
          {t("cardChecks.checklist.solve")}
        </Button>
      ) : null}
    </li>
  );
}
