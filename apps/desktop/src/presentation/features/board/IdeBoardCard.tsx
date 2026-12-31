import { useTranslation } from "react-i18next";
import type { BoardCard } from "@/domain/board/card";
import type { MergeRequestSummary } from "@/domain/mergeRequest/mergeRequest";
import type { CardWorktreeStatus } from "@/domain/worktree/cardWorktreeStatus";
import { CardListItem } from "@/presentation/components/common/CardListItem";

type IdeBoardCardProps = {
  card: BoardCard;
  worktree?: CardWorktreeStatus | null;
  mergeRequest?: MergeRequestSummary | null;
  selected?: boolean;
  draggable?: boolean;
  agentLabel: string;
  stateLabel: string;
  onOpen: () => void;
};

function boardMeta(
  card: BoardCard,
  worktree: CardWorktreeStatus | null | undefined,
  mergeRequest: MergeRequestSummary | null | undefined,
  agentLabel: string,
  stateLabel: string,
  t: (key: string, values?: Record<string, unknown>) => string,
): string {
  if (card.needsYouReason === "pending_approval") {
    return t("nav.needsYou.waitingApproval");
  }
  if (card.needsYouReason) {
    return stateLabel;
  }
  const additions = worktree?.additions ?? 0;
  const deletions = worktree?.deletions ?? 0;
  if (card.boardColumn === "working") {
    if (additions > 0 || deletions > 0) {
      return t("board.card.metaDiff", {
        agent: agentLabel,
        additions: t("board.card.additions", { count: additions }),
        deletions: t("board.card.deletions", { count: deletions }),
      });
    }
    return agentLabel;
  }
  if (card.boardColumn === "in_review") {
    if (mergeRequest) {
      if (mergeRequest.pipeline) {
        return t("board.card.metaPrDetail", {
          number: mergeRequest.number,
          ci: t(`board.card.ci.${mergeRequest.pipeline}`),
        });
      }
      return t("board.card.metaPrNumber", { number: mergeRequest.number });
    }
    return t("board.card.metaPr");
  }
  if (card.boardColumn === "done") {
    return t(`cardStage.${card.stage}`);
  }
  return t("board.card.queued");
}

/** Board card: shared CardListItem in board density. */
export function IdeBoardCard({
  card,
  worktree,
  mergeRequest,
  selected = false,
  draggable = false,
  agentLabel,
  stateLabel,
  onOpen,
}: IdeBoardCardProps) {
  const { t } = useTranslation();
  const displayId = (card.humanId ?? card.id).toUpperCase();
  return (
    <CardListItem
      title={card.title}
      idLabel={displayId}
      stage={t(`cardStage.${card.stage}`)}
      branch={worktree?.branch ?? null}
      detail={boardMeta(card, worktree, mergeRequest, agentLabel, stateLabel, t)}
      selected={selected}
      density="board"
      testId="kanban-card"
      cardId={card.id}
      draggable={draggable}
      onSelect={onOpen}
    />
  );
}
