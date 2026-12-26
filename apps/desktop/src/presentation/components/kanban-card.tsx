import { cva } from "class-variance-authority";
import { motion } from "motion/react";
import type { ComponentProps } from "react";
import { useTranslation } from "react-i18next";
import type { BoardColumn } from "@/domain/board/boardColumn";
import type { BoardCard } from "@/domain/board/card";
import type { CardStatus } from "@/domain/board/cardStatus";
import { TypeChip } from "@/presentation/components/orch/TypeChip";
import { Badge } from "@/presentation/components/ui/badge";
import { Card } from "@/presentation/components/ui/card";
import { StepBar } from "@/presentation/components/ui/step-bar";
import { cn } from "@/presentation/lib/cn";

const kanbanCardAccent = cva(
  "gap-2 border-l-[2.5px] py-3 shadow-sm transition-shadow hover:shadow-md",
  {
    variants: {
      accent: {
        agent: "border-l-primary bg-card",
        you: "border-l-destructive/80 bg-card",
        waiting: "border-l-border bg-card",
        homolog: "border-l-board-staging-accent bg-card",
        done: "border-l-project-ready-accent bg-card opacity-90",
      },
    },
  },
);

type KanbanCardProps = Omit<ComponentProps<typeof Card>, "children"> & {
  card: BoardCard;
  onOpen?: () => void;
};

/** Kanban v2 card with column accent, metadata, and nine-step journey bar. */
export function KanbanCard({ card, onOpen, className, ...props }: KanbanCardProps) {
  const { t } = useTranslation();
  const column = card.boardColumn ?? statusToBoardColumn(card.status);
  const accent = column;
  const needsYou = column === "you" && card.needsYouReason;

  const stepLabel = (step: string) => t(`cardJourney.steps.${step}`);

  return (
    <motion.article
      layout
      initial={{ opacity: 0, y: 6 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, scale: 0.98 }}
      transition={{ duration: 0.2 }}
    >
      <Card
        data-testid="kanban-card"
        data-card-id={card.id}
        className={cn(kanbanCardAccent({ accent }), className)}
        {...props}
      >
        <button type="button" className="flex w-full flex-col gap-2 text-left" onClick={onOpen}>
          <motion.div layout className="space-y-2">
            <div className="flex items-start justify-between gap-2">
              <span className="line-clamp-2 text-sm font-semibold leading-snug">{card.title}</span>
              <span className="shrink-0 font-mono text-[10px] text-text-muted">{card.id}</span>
            </div>
            <motion.div layout className="flex flex-wrap items-center gap-1">
              <TypeChip cardType={card.cardType} />
              <Badge variant="secondary" className="text-[10px]">
                {t(`board.card.size.${card.cardSize}`)}
              </Badge>
              {needsYou ? (
                <Badge variant="destructive" className="text-[10px]" data-testid="kanban-needs-you">
                  {t(`board.needsYou.${card.needsYouReason}`)}
                </Badge>
              ) : null}
            </motion.div>
            {card.labels.length > 0 ? (
              <div className="flex flex-wrap gap-1">
                {card.labels.map((label) => (
                  <Badge
                    key={label.id}
                    variant="outline"
                    className="gap-1 text-[10px] font-normal"
                    style={{ borderColor: label.swatch, color: label.swatch }}
                  >
                    <span
                      className="size-1.5 rounded-full"
                      style={{ backgroundColor: label.swatch }}
                      aria-hidden
                    />
                    {label.name}
                  </Badge>
                ))}
              </div>
            ) : null}
            {card.estimatedCostUsd > 0 ? (
              <p className="text-[10px] font-medium text-text-muted">
                {t("board.card.cost", { value: card.estimatedCostUsd.toFixed(2) })}
              </p>
            ) : null}
            <StepBar
              steps={card.journeySteps}
              stepLabel={stepLabel}
              currentStep={card.journeySteps.find((s) => s.status === "active")?.step}
            />
          </motion.div>
        </button>
      </Card>
    </motion.article>
  );
}

function statusToBoardColumn(status: CardStatus): BoardColumn {
  switch (status) {
    case "with_agent":
      return "agent";
    case "with_you":
      return "you";
    case "staging":
      return "homolog";
    case "done":
      return "done";
    default:
      return "waiting";
  }
}

export { kanbanCardAccent };
