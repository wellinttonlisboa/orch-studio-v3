import { AnimatePresence } from "motion/react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useBoard } from "@/application/useCases/board/useBoard";
import { useCreateCard } from "@/application/useCases/board/useCreateCard";
import { useDeleteCard } from "@/application/useCases/board/useDeleteCard";
import { useMoveCard } from "@/application/useCases/board/useMoveCard";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import type { BoardCard as BoardCardModel } from "@/domain/board/card";
import { CARD_STATUS_ORDER, type CardStatus } from "@/domain/board/cardStatus";
import { BoardCard } from "@/presentation/components/ui/board-card";
import { BoardColumn } from "@/presentation/components/ui/board-column";
import { Button } from "@/presentation/components/ui/button";
import { EmptyState } from "@/presentation/components/ui/empty-state";
import { Input } from "@/presentation/components/ui/input";
import { StatusPill } from "@/presentation/components/ui/status-pill";
import { SurfaceCard } from "@/presentation/components/ui/surface-card";
import {
  TabNavIndicator,
  Tabs,
  TabsContent,
  TabsListMotion,
  TabsTrigger,
} from "@/presentation/components/ui/tabs";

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
  const [viewMode, setViewMode] = useState<"kanban" | "list">("kanban");
  const [newTitle, setNewTitle] = useState("");

  const cardsByStatus = useMemo(() => {
    const grouped = Object.fromEntries(
      CARD_STATUS_ORDER.map((status) => [status, [] as BoardCardModel[]]),
    ) as Record<CardStatus, BoardCardModel[]>;
    for (const card of boardQuery.data?.cards ?? []) {
      grouped[card.status].push(card);
    }
    return grouped;
  }, [boardQuery.data?.cards]);

  if (!activeProjectId) {
    return <EmptyState title={t("projects.noneActive")} className="max-w-md" />;
  }

  const onCreate = async () => {
    const title = newTitle.trim();
    if (!title) {
      return;
    }
    await createCard.mutateAsync(title);
    setNewTitle("");
  };

  const renderCard = (card: BoardCardModel) => (
    <BoardCard key={card.id} status={card.status}>
      <p className="text-sm font-medium">{card.title}</p>
      <div className="mt-2 flex flex-wrap gap-1">
        {CARD_STATUS_ORDER.filter((status) => status !== card.status).map((status) => (
          <Button
            key={status}
            type="button"
            variant="outline"
            size="xs"
            onClick={() => void moveCard.mutateAsync({ cardId: card.id, status })}
            disabled={moveCard.isPending}
          >
            {t(statusI18nKey[status])}
          </Button>
        ))}
        <Button
          type="button"
          variant="destructive"
          size="xs"
          animatedIcon="trash"
          onClick={() => void deleteCard.mutateAsync(card.id)}
          disabled={deleteCard.isPending}
        >
          {t("action.delete")}
        </Button>
      </div>
    </BoardCard>
  );

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h2 className="text-lg font-semibold">{t("board.section.title")}</h2>
        <Tabs value={viewMode} onValueChange={(value) => setViewMode(value as "kanban" | "list")}>
          <TabsListMotion layoutId="board-view-tabs">
            <TabsTrigger value="kanban" className="relative">
              <TabNavIndicator layoutId="board-view-tabs" active={viewMode === "kanban"} />
              <span className="relative z-10">{t("board.view.kanban")}</span>
            </TabsTrigger>
            <TabsTrigger value="list" className="relative">
              <TabNavIndicator layoutId="board-view-tabs" active={viewMode === "list"} />
              <span className="relative z-10">{t("board.view.list")}</span>
            </TabsTrigger>
          </TabsListMotion>
        </Tabs>
      </div>

      <div className="flex flex-wrap gap-2">
        <Input
          className="min-w-[12rem] flex-1"
          value={newTitle}
          onChange={(event) => setNewTitle(event.target.value)}
          placeholder={t("board.card.newPlaceholder")}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              void onCreate();
            }
          }}
        />
        <Button animatedIcon="plus" onClick={() => void onCreate()} disabled={createCard.isPending}>
          {t("board.card.add")}
        </Button>
      </div>

      {boardQuery.isLoading ? <p className="text-sm">{t("state.loading")}</p> : null}
      {boardQuery.isError ? (
        <p className="text-sm text-[var(--color-destructive)]">{t("state.error")}</p>
      ) : null}

      <Tabs value={viewMode}>
        <TabsContent value="kanban" className="mt-0">
          <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-4">
            {CARD_STATUS_ORDER.map((status) => (
              <BoardColumn key={status} status={status}>
                <h3 className="text-xs font-semibold uppercase tracking-wider text-[var(--color-text-secondary)]">
                  {t(statusI18nKey[status])}
                </h3>
                <AnimatePresence mode="popLayout">
                  <div className="space-y-2">
                    {cardsByStatus[status].map((card) => renderCard(card))}
                  </div>
                </AnimatePresence>
                {cardsByStatus[status].length === 0 ? (
                  <p className="text-xs text-[var(--color-text-secondary)]">
                    {t("board.emptyColumn")}
                  </p>
                ) : null}
              </BoardColumn>
            ))}
          </div>
        </TabsContent>
        <TabsContent value="list" className="mt-0">
          <SurfaceCard variant="outline" padding="none">
            <ul className="divide-y divide-[var(--color-border-hairline)]">
              {boardQuery.data?.cards.map((card) => (
                <li key={card.id} className="flex items-center justify-between gap-3 px-4 py-3">
                  <span className="font-medium">{card.title}</span>
                  <StatusPill status={card.status}>{t(statusI18nKey[card.status])}</StatusPill>
                </li>
              ))}
              {(boardQuery.data?.cards.length ?? 0) === 0 ? (
                <li className="px-4 py-6 text-center text-sm text-[var(--color-text-secondary)]">
                  {t("board.empty")}
                </li>
              ) : null}
            </ul>
          </SurfaceCard>
        </TabsContent>
      </Tabs>
    </div>
  );
}
