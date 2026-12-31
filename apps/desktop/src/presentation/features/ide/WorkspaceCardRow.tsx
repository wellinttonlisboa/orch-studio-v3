import { GitBranch } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { BoardCard } from "@/domain/board/card";
import type { CardWorktreeStatus } from "@/domain/worktree/cardWorktreeStatus";
import { cn } from "@/presentation/lib/cn";

type WorkspaceCardRowProps = {
  card: BoardCard;
  worktree: CardWorktreeStatus | undefined;
  agentLabel: string | null;
  selected: boolean;
  onSelect: () => void;
};

export function WorkspaceCardRow({
  card,
  worktree,
  agentLabel,
  selected,
  onSelect,
}: WorkspaceCardRowProps) {
  const { t } = useTranslation();
  const id = card.humanId ?? card.id;
  const dirty = Boolean(
    worktree && (worktree.additions > 0 || worktree.deletions > 0 || worktree.dirty),
  );
  const needsYou = Boolean(card.needsYouReason);

  return (
    <button
      type="button"
      onClick={onSelect}
      data-testid={`workspace-card-${card.id}`}
      className={cn(
        "flex w-full flex-col gap-0.5 rounded-[7px] border border-transparent px-2 py-1.5 text-left",
        selected && "border-accent-brand/40 bg-surface-elevated shadow-sm",
      )}
    >
      <span className="flex items-center justify-between gap-1">
        <span className="truncate text-[12px] font-semibold text-text-primary">
          {t("ide.sidebar.cardTitle", { id, title: card.title })}
        </span>
        {dirty ? (
          <span className="flex shrink-0 gap-1 font-mono text-[10.5px]">
            <span className="text-status-emerald">
              {t("ide.sidebar.additions", { count: worktree?.additions ?? 0 })}
            </span>
            <span className="text-status-rose">
              {t("ide.sidebar.deletions", { count: worktree?.deletions ?? 0 })}
            </span>
          </span>
        ) : (
          <span className="shrink-0 text-[10px] text-text-muted">{t("ide.sidebar.clean")}</span>
        )}
      </span>
      {worktree?.branch ? (
        <span className="flex items-center gap-1 truncate font-mono text-[10.5px] text-text-muted">
          <GitBranch className="size-2.5 shrink-0" aria-hidden />
          {worktree.branch}
        </span>
      ) : null}
      <span className="flex items-center justify-between text-[10.5px] text-text-muted">
        <span className="inline-flex items-center gap-1">
          <span
            className={cn(
              "size-1.5 rounded-full",
              needsYou ? "bg-status-amber" : agentLabel ? "bg-status-emerald" : "bg-text-muted",
            )}
          />
          {needsYou
            ? t("ide.sidebar.needsYouCount", { count: card.pendingApprovalCount || 1 })
            : agentLabel
              ? t("ide.sidebar.agentStage", {
                  agent: agentLabel,
                  stage: t(`cardStage.${card.stage}`),
                })
              : t(`cardStage.${card.stage}`)}
        </span>
        <span>
          {needsYou
            ? t(`cardStage.${card.stage}`)
            : dirty
              ? t("ide.sidebar.uncommitted")
              : t("ide.sidebar.ahead", { count: 0 })}
        </span>
      </span>
    </button>
  );
}
