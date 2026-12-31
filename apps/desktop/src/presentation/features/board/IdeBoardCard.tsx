import { GitBranch } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { BoardCard } from "@/domain/board/card";
import type { CardWorktreeStatus } from "@/domain/worktree/cardWorktreeStatus";
import { cn } from "@/presentation/lib/cn";

type IdeBoardCardProps = {
  card: BoardCard;
  worktree?: CardWorktreeStatus | null;
  selected?: boolean;
  draggable?: boolean;
  agentLabel: string;
  stateLabel: string;
  actionLabel: string;
  onOpen: () => void;
  onAction: () => void;
};

/** Compozy board card: id, stage chip, diff, title, branch, agent, and action. */
export function IdeBoardCard({
  card,
  worktree,
  selected = false,
  draggable = false,
  agentLabel,
  stateLabel,
  actionLabel,
  onOpen,
  onAction,
}: IdeBoardCardProps) {
  const { t } = useTranslation();
  const displayId = (card.humanId ?? card.id).toUpperCase();
  const additions = worktree?.additions ?? 0;
  const deletions = worktree?.deletions ?? 0;
  const clean = additions === 0 && deletions === 0;
  const branch = worktree?.branch ?? null;

  return (
    <article
      data-testid="kanban-card"
      data-card-id={card.id}
      draggable={draggable}
      onDragStart={(event) => {
        event.dataTransfer.setData("text/card-id", card.id);
      }}
      className={cn(
        "flex flex-col gap-1.5 rounded-lg border bg-surface-elevated px-2.5 py-2",
        selected ? "border-accent-brand ring-2 ring-accent-brand/20" : "border-border-hairline",
      )}
    >
      <button type="button" className="flex w-full flex-col gap-1.5 text-left" onClick={onOpen}>
        <div className="flex items-center justify-between gap-1">
          <span className="flex min-w-0 items-center gap-1.5">
            <span className="font-mono text-[10px] font-semibold text-text-muted">{displayId}</span>
            <span
              className="inline-flex h-4 items-center rounded border border-border-hairline bg-surface-canvas px-1.5 text-[9.5px] font-medium text-text-muted"
              data-testid="kanban-card-stage"
            >
              {t(`cardStage.${card.stage}`)}
            </span>
          </span>
          {clean ? (
            <span className="text-[10.5px] text-text-muted" data-testid="kanban-card-diff">
              {t("board.card.clean")}
            </span>
          ) : (
            <span className="font-mono text-[10.5px]" data-testid="kanban-card-diff">
              <span className="text-status-emerald">
                {t("board.card.additions", { count: additions })}
              </span>{" "}
              <span className="text-status-rose">
                {t("board.card.deletions", { count: deletions })}
              </span>
            </span>
          )}
        </div>
        <span className="line-clamp-2 text-[12px] font-semibold leading-snug text-text-primary">
          {card.title}
        </span>
        {branch ? (
          <span
            className="inline-flex max-w-full items-center gap-1 truncate rounded border border-border-hairline bg-surface-canvas px-1.5 py-0.5 font-mono text-[10px] text-text-muted"
            data-testid="kanban-card-branch"
          >
            <GitBranch className="size-3 shrink-0" aria-hidden />
            {branch}
          </span>
        ) : null}
      </button>
      <div className="flex items-center justify-between gap-1 border-t border-border-hairline pt-1 text-[10.5px] text-text-muted">
        <span className="flex min-w-0 items-center gap-1 truncate">
          <span
            className={
              card.boardColumn === "needs_you"
                ? "size-1.5 shrink-0 rounded-full bg-status-amber"
                : card.boardColumn === "working" || card.boardColumn === "done"
                  ? "size-1.5 shrink-0 rounded-full bg-status-emerald"
                  : "size-1.5 shrink-0 rounded-full bg-text-muted"
            }
            aria-hidden
          />
          <span className="truncate">
            {agentLabel}
            {stateLabel ? ` · ${stateLabel}` : ""}
          </span>
        </span>
        <button
          type="button"
          className="shrink-0 font-medium text-accent-brand"
          data-testid="kanban-card-action"
          onClick={onAction}
        >
          {actionLabel}
        </button>
      </div>
    </article>
  );
}
