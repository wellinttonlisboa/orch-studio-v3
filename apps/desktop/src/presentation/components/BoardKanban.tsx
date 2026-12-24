import { useNavigate } from "@tanstack/react-router";
import { AnimatePresence, motion } from "motion/react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useBoard } from "@/application/useCases/board/useBoard";
import { useCreateCard } from "@/application/useCases/board/useCreateCard";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import type { BoardCard as BoardCardModel } from "@/domain/board/card";
import type { CardPhase } from "@/domain/board/cardPhase";
import { CARD_SIZE_ORDER, type CardSize } from "@/domain/board/cardSize";
import {
  CARD_STATUS_ORDER,
  type CardStatus,
  WITH_AGENT_WIP_LIMIT,
} from "@/domain/board/cardStatus";
import { CARD_TYPE_ORDER, type CardType } from "@/domain/board/cardType";
import { KanbanCard } from "@/presentation/components/kanban-card";
import { BoardColumn } from "@/presentation/components/ui/board-column";
import { Button } from "@/presentation/components/ui/button";
import { Empty, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";
import { Input } from "@/presentation/components/ui/input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";
import { Tabs, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";

const statusI18nKey: Record<CardStatus, string> = {
  with_agent: "board.status.withAgent",
  with_you: "board.status.withYou",
  waiting: "board.status.waiting",
  staging: "board.status.staging",
  done: "board.status.done",
};

type TypeFilter = "all" | CardType;

export function BoardKanban() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { activeProjectId } = useActiveProject();
  const boardQuery = useBoard(activeProjectId);
  const createCard = useCreateCard(activeProjectId);
  const [typeFilter, setTypeFilter] = useState<TypeFilter>("all");
  const [newTitle, setNewTitle] = useState("");
  const [newCardType, setNewCardType] = useState<CardType>("feature");
  const [newCardSize, setNewCardSize] = useState<CardSize>("medium");

  const phaseLabel = (phase: CardPhase) => t(`board.card.phase.${phase}`);

  const filteredCards = useMemo(() => {
    const cards = boardQuery.data?.cards ?? [];
    if (typeFilter === "all") {
      return cards;
    }
    return cards.filter((card) => card.cardType === typeFilter);
  }, [boardQuery.data?.cards, typeFilter]);

  const cardsByStatus = useMemo(() => {
    const grouped = Object.fromEntries(
      CARD_STATUS_ORDER.map((status) => [status, [] as BoardCardModel[]]),
    ) as Record<CardStatus, BoardCardModel[]>;
    for (const card of filteredCards) {
      grouped[card.status].push(card);
    }
    return grouped;
  }, [filteredCards]);

  const withAgentCount = cardsByStatus.with_agent.length;

  if (!activeProjectId) {
    return (
      <Empty className="max-w-md border border-dashed">
        <EmptyHeader>
          <EmptyTitle>{t("projects.noneActive")}</EmptyTitle>
        </EmptyHeader>
      </Empty>
    );
  }

  const onCreate = async () => {
    const title = newTitle.trim();
    if (!title) {
      return;
    }
    await createCard.mutateAsync({
      title,
      cardType: newCardType,
      cardSize: newCardSize,
    });
    setNewTitle("");
  };

  return (
    <div className="space-y-4" data-testid="board-kanban">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h2 className="text-lg font-semibold">{t("board.section.title")}</h2>
        <Tabs
          value={typeFilter}
          onValueChange={(value) => setTypeFilter(value as TypeFilter)}
          data-testid="board-type-filter"
        >
          <TabsList>
            <TabsTrigger value="all" data-testid="board-filter-all">
              {t("board.filter.all")}
            </TabsTrigger>
            {CARD_TYPE_ORDER.map((cardType) => (
              <TabsTrigger key={cardType} value={cardType} data-testid={`board-filter-${cardType}`}>
                {t(`board.card.type.${cardType}`)}
              </TabsTrigger>
            ))}
          </TabsList>
        </Tabs>
      </div>

      <div className="flex flex-wrap items-end gap-2">
        <Input
          data-testid="board-new-card-title"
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
        <div className="flex flex-col gap-1">
          <span className="text-xs text-text-secondary">{t("board.card.type.label")}</span>
          <Select value={newCardType} onValueChange={(value) => setNewCardType(value as CardType)}>
            <SelectTrigger size="sm" aria-label={t("board.card.type.label")}>
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {CARD_TYPE_ORDER.map((cardType) => (
                <SelectItem key={cardType} value={cardType}>
                  {t(`board.card.type.${cardType}`)}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
        <div className="flex flex-col gap-1">
          <span className="text-xs text-text-secondary">{t("board.card.size.label")}</span>
          <Select value={newCardSize} onValueChange={(value) => setNewCardSize(value as CardSize)}>
            <SelectTrigger size="sm" aria-label={t("board.card.size.label")}>
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {CARD_SIZE_ORDER.map((cardSize) => (
                <SelectItem key={cardSize} value={cardSize}>
                  {t(`board.card.size.${cardSize}`)}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
        <Button
          data-testid="board-create-card"
          animatedIcon="plus"
          onClick={() => void onCreate()}
          disabled={createCard.isPending}
        >
          {t("board.card.add")}
        </Button>
      </div>

      {boardQuery.isLoading ? <p className="text-sm">{t("state.loading")}</p> : null}
      {boardQuery.isError ? <p className="text-sm text-destructive">{t("state.error")}</p> : null}

      <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-5">
        {CARD_STATUS_ORDER.map((status) => (
          <BoardColumn key={status} status={status}>
            <div className="flex items-baseline justify-between gap-2">
              <h3 className="text-xs font-semibold uppercase tracking-wider text-text-secondary">
                {t(statusI18nKey[status])}
              </h3>
              {status === "with_agent" ? (
                <span
                  className="text-[10px] font-medium text-text-muted"
                  data-testid="board-wip-with-agent"
                >
                  {t("board.wip.label", {
                    count: withAgentCount,
                    max: WITH_AGENT_WIP_LIMIT,
                  })}
                </span>
              ) : null}
            </div>
            <AnimatePresence mode="popLayout">
              <motion.div layout className="space-y-2">
                {cardsByStatus[status].map((card) => (
                  <KanbanCard
                    key={card.id}
                    card={card}
                    phaseLabel={phaseLabel}
                    onOpen={() => navigate({ to: "/board/$cardId", params: { cardId: card.id } })}
                  />
                ))}
              </motion.div>
            </AnimatePresence>
            {cardsByStatus[status].length === 0 ? (
              <p className="text-xs text-text-secondary">{t("board.emptyColumn")}</p>
            ) : null}
          </BoardColumn>
        ))}
      </div>
    </div>
  );
}
