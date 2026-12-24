import { cva, type VariantProps } from "class-variance-authority";
import { motion } from "motion/react";
import type { ComponentProps } from "react";
import { useTranslation } from "react-i18next";
import type { BoardCard } from "@/domain/board/card";
import type { CardPhase } from "@/domain/board/cardPhase";
import type { CardStatus } from "@/domain/board/cardStatus";
import { Badge } from "@/presentation/components/ui/badge";
import { Card } from "@/presentation/components/ui/card";
import { StepBar } from "@/presentation/components/ui/step-bar";
import { cn } from "@/presentation/lib/cn";

const kanbanCardAccent = cva(
  "gap-2 border-l-[3px] py-3 shadow-sm transition-shadow hover:shadow-md",
  {
    variants: {
      accent: {
        agent: "border-l-primary bg-card",
        you: "border-l-destructive/80 bg-card",
        idle: "border-l-border bg-card",
        blocked: "border-l-destructive bg-destructive-muted/30",
        ok: "border-l-project-ready-accent bg-card opacity-90",
        staging: "border-l-board-staging-accent bg-card",
      },
    },
  },
);

function statusAccent(
  status: CardStatus,
): NonNullable<VariantProps<typeof kanbanCardAccent>["accent"]> {
  switch (status) {
    case "with_agent":
      return "agent";
    case "with_you":
      return "you";
    case "waiting":
      return "idle";
    case "staging":
      return "staging";
    case "done":
      return "ok";
    default:
      return "idle";
  }
}

type KanbanCardProps = Omit<ComponentProps<typeof Card>, "children"> & {
  card: BoardCard;
  phaseLabel: (phase: CardPhase) => string;
  onOpen?: () => void;
};

/** Kanban v2 card with column accent, metadata, and pipeline step bar. */
export function KanbanCard({ card, phaseLabel, onOpen, className, ...props }: KanbanCardProps) {
  const { t } = useTranslation();
  const accent = statusAccent(card.status);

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
            <motion.div layout className="flex flex-wrap gap-1">
              <Badge variant="outline" className="text-[10px]">
                {t(`board.card.type.${card.cardType}`)}
              </Badge>
              <Badge variant="secondary" className="text-[10px]">
                {t(`board.card.size.${card.cardSize}`)}
              </Badge>
            </motion.div>
            <p className="text-xs text-text-secondary">{phaseLabel(card.phase)}</p>
            {card.estimatedCostUsd > 0 ? (
              <p className="text-[10px] font-medium text-text-muted">
                {t("board.card.cost", { value: card.estimatedCostUsd.toFixed(2) })}
              </p>
            ) : null}
            <StepBar
              currentPhase={card.phase}
              activePhases={card.activePhases}
              phaseLabel={phaseLabel}
            />
          </motion.div>
        </button>
      </Card>
    </motion.article>
  );
}

export { kanbanCardAccent };
