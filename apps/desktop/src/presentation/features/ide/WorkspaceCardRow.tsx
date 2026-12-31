import { useTranslation } from "react-i18next";
import type { BoardCard } from "@/domain/board/card";
import type { CardWorktreeStatus } from "@/domain/worktree/cardWorktreeStatus";
import { CardListItem } from "@/presentation/components/common/CardListItem";
import type { StatusDotTone } from "@/presentation/components/common/StatusDot";

type WorkspaceCardRowProps = {
  card: BoardCard;
  worktree: CardWorktreeStatus | undefined;
  agentLabel: string | null;
  selected: boolean;
  density?: "tree" | "list";
  onSelect: () => void;
};

function toneOf(card: BoardCard, agentLabel: string | null): StatusDotTone {
  if (card.needsYouReason) {
    return "amber";
  }
  if (card.boardColumn === "in_review") {
    return "accent";
  }
  if (agentLabel || card.boardColumn === "working") {
    return "green";
  }
  return "muted";
}

function metaOf(
  card: BoardCard,
  worktree: CardWorktreeStatus | undefined,
  t: (key: string, values?: Record<string, unknown>) => string,
): string {
  if (card.needsYouReason) {
    return String(card.pendingApprovalCount || 1);
  }
  if (worktree && (worktree.additions > 0 || worktree.deletions > 0)) {
    return t("ide.sidebar.additions", { count: worktree.additions });
  }
  if (card.boardColumn === "in_review") {
    return t("ide.sidebar.pr");
  }
  if (worktree?.dirty) {
    return t("ide.sidebar.ahead", { count: 1 });
  }
  return t("ide.sidebar.clean");
}

/** Workspace tree and stacked-list adapter around the shared card row. */
export function WorkspaceCardRow({
  card,
  worktree,
  agentLabel,
  selected,
  density = "tree",
  onSelect,
}: WorkspaceCardRowProps) {
  const { t } = useTranslation();
  const id = card.humanId ?? card.id;
  return (
    <CardListItem
      title={t("ide.sidebar.cardTitle", { id, title: card.title })}
      meta={metaOf(card, worktree, t)}
      stage={t(`cardStage.${card.stage}`)}
      detail={
        card.needsYouReason
          ? t("ide.sidebar.needsYouCount", { count: card.pendingApprovalCount || 1 })
          : agentLabel
            ? t("ide.sidebar.agentStage", {
                agent: agentLabel,
                stage: t(`cardStage.${card.stage}`),
              })
            : t(`cardStage.${card.stage}`)
      }
      tone={toneOf(card, agentLabel)}
      selected={selected}
      density={density}
      testId={`workspace-card-${card.id}`}
      onSelect={onSelect}
    />
  );
}
