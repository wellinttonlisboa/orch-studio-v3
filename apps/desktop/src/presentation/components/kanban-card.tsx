import { cva } from "class-variance-authority";
import { GitBranch } from "lucide-react";
import { motion } from "motion/react";
import type { ComponentProps } from "react";
import { useTranslation } from "react-i18next";
import type { BoardCard } from "@/domain/board/card";
import type { CardStage } from "@/domain/board/cardStage";
import type { CardWorktreeStatus } from "@/domain/worktree/cardWorktreeStatus";
import { Badge } from "@/presentation/components/ui/badge";
import { Card } from "@/presentation/components/ui/card";
import { StageBar } from "@/presentation/components/ui/stage-bar";
import { cn } from "@/presentation/lib/cn";

const kanbanCardAccent = cva(
  "gap-2 border-l-[2.5px] px-3 py-3 shadow-sm transition-shadow hover:shadow-md",
  {
    variants: {
      accent: {
        working: "border-l-primary bg-card",
        needs_you: "border-l-destructive/80 bg-card",
        waiting: "border-l-border bg-card",
        in_review: "border-l-board-staging-accent bg-card",
        done: "border-l-project-ready-accent bg-card opacity-90",
      },
    },
  },
);

type KanbanCardProps = Omit<ComponentProps<typeof Card>, "children"> & {
  card: BoardCard;
  worktree?: CardWorktreeStatus | null;
  onOpen?: () => void;
};

/** Board card: short id, diff, title, branch chip, size, and stage progress. */
export function KanbanCard({ card, worktree, onOpen, className, ...props }: KanbanCardProps) {
  const { t } = useTranslation();
  const displayId = card.humanId ?? card.id;
  const additions = worktree?.additions ?? 0;
  const deletions = worktree?.deletions ?? 0;
  const clean = additions === 0 && deletions === 0;
  const branch = worktree?.branch ?? null;
  const column = card.boardColumn ?? "waiting";
  const needsYou = column === "needs_you" && card.needsYouReason;
  const stageLabel = (stage: CardStage) => t(`cardStage.${stage}`);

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
        className={cn(kanbanCardAccent({ accent: column }), className)}
        {...props}
      >
        <button type="button" className="flex w-full flex-col gap-2 text-left" onClick={onOpen}>
          <div className="flex items-start justify-between gap-2">
            <span className="font-mono text-[11px] font-medium text-text-muted">{displayId}</span>
            {clean ? (
              <span className="text-[11px] text-text-muted" data-testid="kanban-card-diff">
                {t("board.card.clean")}
              </span>
            ) : (
              <span className="font-mono text-[11px]" data-testid="kanban-card-diff">
                <span className="text-status-emerald">
                  {t("board.card.additions", { count: additions })}
                </span>{" "}
                <span className="text-destructive">
                  {t("board.card.deletions", { count: deletions })}
                </span>
              </span>
            )}
          </div>
          <span className="line-clamp-2 text-sm font-semibold leading-snug">{card.title}</span>
          <div className="flex flex-wrap items-center gap-1">
            <Badge variant="secondary" className="text-[10px]">
              {t(`board.card.size.${card.cardSize}`)}
            </Badge>
            {needsYou ? (
              <Badge
                variant="destructive"
                className="w-fit text-[10px]"
                data-testid="kanban-needs-you"
              >
                {t(`board.needsYou.${card.needsYouReason}`)}
              </Badge>
            ) : null}
          </div>
          {branch ? (
            <Badge
              variant="outline"
              className="w-fit gap-1 font-mono text-[10px] font-normal"
              data-testid="kanban-card-branch"
            >
              <GitBranch className="size-3" aria-hidden />
              {branch}
            </Badge>
          ) : null}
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
          <StageBar stages={card.stages} stageLabel={stageLabel} currentStage={card.stage} />
        </button>
      </Card>
    </motion.article>
  );
}

export { kanbanCardAccent };
