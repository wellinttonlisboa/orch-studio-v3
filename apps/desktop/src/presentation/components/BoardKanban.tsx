import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import {
  useBoard,
  useCreateCard,
  useDeleteCard,
  useMoveCard,
} from "@/application/useCases/useBoard";
import type { BoardCard } from "@/domain/board/card";
import { CARD_STATUS_ORDER, type CardStatus } from "@/domain/board/cardStatus";

type BoardViewMode = "kanban" | "list";

const statusI18nKey: Record<CardStatus, string> = {
  backlog: "board.status.backlog",
  in_progress: "board.status.inProgress",
  blocked: "board.status.blocked",
  done: "board.status.done",
};

export function BoardKanban() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const boardQuery = useBoard(activeProjectId);
  const createCard = useCreateCard(activeProjectId);
  const moveCard = useMoveCard(activeProjectId);
  const deleteCard = useDeleteCard(activeProjectId);
  const [viewMode, setViewMode] = useState<BoardViewMode>("kanban");
  const [newTitle, setNewTitle] = useState("");

  const cardsByStatus = useMemo(() => {
    const grouped = Object.fromEntries(
      CARD_STATUS_ORDER.map((status) => [status, [] as BoardCard[]]),
    ) as Record<CardStatus, BoardCard[]>;
    for (const card of boardQuery.data?.cards ?? []) {
      grouped[card.status].push(card);
    }
    return grouped;
  }, [boardQuery.data?.cards]);

  if (!activeProjectId) {
    return <p className="text-sm text-[var(--color-text-secondary)]">{t("projects.noneActive")}</p>;
  }

  const onCreate = async () => {
    const title = newTitle.trim();
    if (!title) {
      return;
    }
    await createCard.mutateAsync(title);
    setNewTitle("");
  };

  const renderCard = (card: BoardCard) => (
    <article key={card.id} className={`board-card board-card--${card.status}`}>
      <p className="text-sm font-medium">{card.title}</p>
      <div className="mt-2 flex flex-wrap gap-1">
        {CARD_STATUS_ORDER.filter((status) => status !== card.status).map((status) => (
          <button
            key={status}
            type="button"
            className="rounded border border-[var(--color-border-subtle)] px-1.5 py-0.5 text-[10px] uppercase tracking-wide"
            onClick={() => void moveCard.mutateAsync({ cardId: card.id, status })}
            disabled={moveCard.isPending}
          >
            {t(statusI18nKey[status])}
          </button>
        ))}
        <button
          type="button"
          className="rounded border border-red-500/40 px-1.5 py-0.5 text-[10px] text-red-400"
          onClick={() => void deleteCard.mutateAsync(card.id)}
          disabled={deleteCard.isPending}
        >
          {t("action.delete")}
        </button>
      </div>
    </article>
  );

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h2 className="text-lg font-semibold">{t("board.section.title")}</h2>
        <div className="flex gap-2">
          <button
            type="button"
            className={`rounded px-2 py-1 text-xs ${viewMode === "kanban" ? "bg-[var(--color-accent-muted)]" : "border border-[var(--color-border-subtle)]"}`}
            onClick={() => setViewMode("kanban")}
          >
            {t("board.view.kanban")}
          </button>
          <button
            type="button"
            className={`rounded px-2 py-1 text-xs ${viewMode === "list" ? "bg-[var(--color-accent-muted)]" : "border border-[var(--color-border-subtle)]"}`}
            onClick={() => setViewMode("list")}
          >
            {t("board.view.list")}
          </button>
        </div>
      </div>

      <div className="flex flex-wrap gap-2">
        <input
          className="min-w-[12rem] flex-1 rounded border border-[var(--color-border-subtle)] bg-[var(--color-surface-1)] px-2 py-1.5 text-sm"
          value={newTitle}
          onChange={(event) => setNewTitle(event.target.value)}
          placeholder={t("board.card.newPlaceholder")}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              void onCreate();
            }
          }}
        />
        <button
          type="button"
          className="rounded bg-[var(--color-accent)] px-3 py-1.5 text-sm text-white disabled:opacity-50"
          onClick={() => void onCreate()}
          disabled={createCard.isPending}
        >
          {t("board.card.add")}
        </button>
      </div>

      {boardQuery.isLoading ? <p className="text-sm">{t("state.loading")}</p> : null}
      {boardQuery.isError ? <p className="text-sm text-red-500">{t("state.error")}</p> : null}

      {viewMode === "kanban" ? (
        <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-4">
          {CARD_STATUS_ORDER.map((status) => (
            <section key={status} className={`board-column board-column--${status}`}>
              <h3 className="board-column-title">{t(statusI18nKey[status])}</h3>
              <div className="space-y-2">
                {cardsByStatus[status].map((card) => renderCard(card))}
                {cardsByStatus[status].length === 0 ? (
                  <p className="text-xs text-[var(--color-text-secondary)]">
                    {t("board.emptyColumn")}
                  </p>
                ) : null}
              </div>
            </section>
          ))}
        </div>
      ) : (
        <ul className="divide-y divide-[var(--color-border-subtle)] rounded-lg border border-[var(--color-border-subtle)]">
          {boardQuery.data?.cards.map((card) => (
            <li key={card.id} className="flex items-center justify-between gap-3 px-4 py-3">
              <span className="font-medium">{card.title}</span>
              <span className={`board-status-badge board-status-badge--${card.status}`}>
                {t(statusI18nKey[card.status])}
              </span>
            </li>
          ))}
          {(boardQuery.data?.cards.length ?? 0) === 0 ? (
            <li className="px-4 py-6 text-center text-sm text-[var(--color-text-secondary)]">
              {t("board.empty")}
            </li>
          ) : null}
        </ul>
      )}
    </div>
  );
}
