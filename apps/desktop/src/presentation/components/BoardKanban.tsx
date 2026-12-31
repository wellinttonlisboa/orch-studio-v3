import { useQuery } from "@tanstack/react-query";
import { useNavigate, useSearch } from "@tanstack/react-router";
import { AnimatePresence, motion } from "motion/react";
import { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import type { BoardProjectionFilters } from "@/application/ports/boardGateway";
import { useBoardProjection } from "@/application/useCases/board/useBoardProjection";
import { useCreateCard } from "@/application/useCases/board/useCreateCard";
import { useLabelGroups } from "@/application/useCases/board/useLabelGroups";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import { useCardWorktreeStatuses } from "@/application/useCases/worktree/useCardWorktreeStatuses";
import { useWorktreeRemovalAsks } from "@/application/useCases/worktree/useWorktreeRemovalAsks";
import { BOARD_COLUMN_ORDER, type BoardColumn as BoardColumnId } from "@/domain/board/boardColumn";
import type { BoardCard } from "@/domain/board/card";
import { CARD_SIZE_ORDER, type CardSize } from "@/domain/board/cardSize";
import { CARD_WORK_STAGES } from "@/domain/board/cardStage";
import { branchNameFromPickerValue } from "@/domain/git/branchPickerValue";
import { EntityPicker, type EntityPickerItem } from "@/presentation/components/common/EntityPicker";
import { GitBranchPicker } from "@/presentation/components/common/GitBranchPicker";
import { KanbanCard } from "@/presentation/components/kanban-card";
import { BoardColumn } from "@/presentation/components/ui/board-column";
import { Button } from "@/presentation/components/ui/button";
import { Empty, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";
import { Input } from "@/presentation/components/ui/input";
import { Tabs, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { RemoveWorktreeDialog } from "@/presentation/features/board/RemoveWorktreeDialog";
import { WorktreeOnCreateChip } from "@/presentation/features/board/WorktreeOnCreateChip";

type BoardGroupBy = "status" | "stage";
type OwnershipFilter = "mine" | "all";

const columnI18nKey: Record<BoardColumnId, string> = {
  agent: "board.column.agent",
  you: "board.column.you",
  waiting: "board.column.waiting",
  homolog: "board.column.homolog",
  done: "board.column.done",
};

export function BoardKanban() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { focus } = useSearch({ strict: false }) as { focus?: "you" };
  const focusYou = focus === "you";
  const { settings } = useGateways();
  const { activeProjectId } = useActiveProject();
  const settingsQuery = useQuery({
    queryKey: ["settings", "app", settings.kind],
    queryFn: () => settings.getAppSettings(),
  });

  const [groupBy, setGroupBy] = useState<BoardGroupBy>("status");
  const [ownership, setOwnership] = useState<OwnershipFilter>("all");
  const [search, setSearch] = useState("");
  const [labelFilter, setLabelFilter] = useState<string | null>(null);
  const [newTitle, setNewTitle] = useState("");
  const [newCardSize, setNewCardSize] = useState<CardSize>("medium");
  const [newBaseBranch, setNewBaseBranch] = useState<string | null>(null);
  const hubQuery = useProjectsHub();
  const hubEntry = hubQuery.data?.find((row) => row.id === activeProjectId);
  const branchOptions = hubEntry
    ? [...hubEntry.git.localBranches, ...hubEntry.git.remoteBranches]
    : [];
  const defaultRemote = hubEntry?.git.defaultRemote ?? "origin";
  const searchRef = useRef<HTMLInputElement>(null);
  const newTitleRef = useRef<HTMLInputElement>(null);
  const youColumnRef = useRef<HTMLDivElement>(null);

  const projectionFilters: BoardProjectionFilters = useMemo(
    () => ({
      ownership,
      search: search.trim() || undefined,
      labelId: labelFilter,
      viewerHandle: settingsQuery.data?.developerHandle ?? null,
    }),
    [ownership, search, labelFilter, settingsQuery.data?.developerHandle],
  );

  const projectionQuery = useBoardProjection(activeProjectId, projectionFilters);
  const labelGroupsQuery = useLabelGroups(activeProjectId);
  const createCard = useCreateCard(activeProjectId);
  const worktreeStatuses = useCardWorktreeStatuses(activeProjectId);
  const removalAsks = useWorktreeRemovalAsks(activeProjectId);
  const pendingAsk = removalAsks.data?.[0] ?? null;
  const [dismissedAsk, setDismissedAsk] = useState<string | null>(null);

  const sizePickerItems: EntityPickerItem[] = useMemo(
    () =>
      CARD_SIZE_ORDER.map((cardSize) => ({
        id: cardSize,
        label: t(`board.card.size.${cardSize}`),
      })),
    [t],
  );

  const labelPickerItems: EntityPickerItem[] = useMemo(() => {
    const groups = labelGroupsQuery.data ?? [];
    const items: EntityPickerItem[] = [];
    for (const group of groups) {
      for (const label of group.labels) {
        items.push({
          id: label.id,
          label: label.name,
          subtitle: group.name,
          badge: label.swatch,
        });
      }
    }
    return items;
  }, [labelGroupsQuery.data]);

  const cards = projectionQuery.data?.cards ?? [];

  const columns = useMemo(() => {
    if (groupBy === "stage") {
      return CARD_WORK_STAGES.map((stage) => ({
        key: stage,
        title: t(`cardStage.${stage}`),
        cards: cards.filter((card) => card.stage === stage),
      }));
    }
    return BOARD_COLUMN_ORDER.map((column) => ({
      key: column,
      title: t(columnI18nKey[column]),
      cards: cards.filter((card) => (card.boardColumn ?? "waiting") === column),
    }));
  }, [cards, groupBy, t]);

  useEffect(() => {
    if (!focusYou) {
      return;
    }
    setGroupBy("status");
    setOwnership("all");
    setSearch("");
    setLabelFilter(null);
    youColumnRef.current?.scrollIntoView({ block: "nearest", inline: "nearest" });
  }, [focusYou]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.metaKey || event.ctrlKey || event.altKey) {
        return;
      }
      const target = event.target;
      if (
        target instanceof HTMLInputElement ||
        target instanceof HTMLTextAreaElement ||
        (target instanceof HTMLElement && target.isContentEditable)
      ) {
        return;
      }
      if (event.key === "f" || event.key === "F") {
        event.preventDefault();
        searchRef.current?.focus();
      }
      if (event.key === "c" || event.key === "C") {
        event.preventDefault();
        newTitleRef.current?.focus();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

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
    const baseOverride = branchNameFromPickerValue(defaultRemote, newBaseBranch);
    await createCard.mutateAsync({
      title,
      cardSize: newCardSize,
      baseBranchOverride: baseOverride,
    });
    setNewTitle("");
    setNewBaseBranch(null);
  };

  const agentCount = projectionQuery.data?.agentWorkingCount ?? 0;
  const agentLimit = projectionQuery.data?.agentWorkingLimit ?? 2;

  return (
    <div className="space-y-4" data-testid="board-kanban">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h2 className="text-lg font-semibold">{t("board.section.title")}</h2>
        <WorktreeOnCreateChip projectId={activeProjectId} />
        <div className="flex flex-wrap items-center gap-2">
          <Tabs
            value={groupBy}
            onValueChange={(value) => setGroupBy(value as BoardGroupBy)}
            data-testid="board-group-by"
          >
            <TabsList>
              <TabsTrigger value="status" data-testid="board-toolbar-status">
                {t("board.toolbar.groupStatus")}
              </TabsTrigger>
              <TabsTrigger value="stage" data-testid="board-toolbar-stage">
                {t("board.toolbar.groupStage")}
              </TabsTrigger>
            </TabsList>
          </Tabs>
          <Tabs
            value={ownership}
            onValueChange={(value) => setOwnership(value as OwnershipFilter)}
            data-testid="board-ownership"
          >
            <TabsList>
              <TabsTrigger value="mine" data-testid="board-filter-mine">
                {t("board.toolbar.mine")}
              </TabsTrigger>
              <TabsTrigger value="all" data-testid="board-filter-all">
                {t("board.toolbar.all")}
              </TabsTrigger>
            </TabsList>
          </Tabs>
        </div>
      </div>

      <div className="flex flex-wrap items-end gap-2">
        <Input
          ref={searchRef}
          data-testid="board-search"
          className="min-w-[10rem] flex-1"
          value={search}
          onChange={(event) => setSearch(event.target.value)}
          placeholder={t("board.toolbar.searchPlaceholder")}
          aria-label={t("board.toolbar.searchPlaceholder")}
        />
        <div className="min-w-[10rem] flex-1">
          <EntityPicker
            mode="single"
            allowClear
            value={labelFilter}
            onValueChange={setLabelFilter}
            items={labelPickerItems}
            placeholder={t("board.toolbar.labelFilter")}
            searchPlaceholder={t("board.toolbar.labelSearch")}
            emptyLabel={t("board.toolbar.labelEmpty")}
            data-testid="board-label-filter"
          />
        </div>
      </div>

      <div className="flex flex-wrap items-end gap-2">
        <Input
          ref={newTitleRef}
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
        <div className="min-w-[7rem]">
          <EntityPicker
            mode="single"
            value={newCardSize}
            onValueChange={(value) => setNewCardSize((value ?? "medium") as CardSize)}
            items={sizePickerItems}
            placeholder={t("board.card.size.label")}
            searchPlaceholder={t("board.toolbar.sizeSearch")}
            emptyLabel={t("board.toolbar.pickerEmpty")}
            data-testid="board-new-card-size"
          />
        </div>
        <div className="min-w-[10rem] flex-1">
          <GitBranchPicker
            branchNames={branchOptions}
            value={newBaseBranch}
            onValueChange={setNewBaseBranch}
            placeholderKey="board.card.baseBranch.label"
            data-testid="board-new-card-base-branch"
          />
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

      {projectionQuery.isLoading ? <p className="text-sm">{t("state.loading")}</p> : null}
      {projectionQuery.isError ? (
        <p className="text-sm text-destructive">{t("state.error")}</p>
      ) : null}

      <div
        className={`grid gap-3 md:grid-cols-2 ${groupBy === "stage" ? "xl:grid-cols-6" : "xl:grid-cols-5"}`}
      >
        {columns.map((column) => {
          const boardColumnKey = groupBy === "status" ? (column.key as BoardColumnId) : undefined;
          return (
            <BoardColumn
              key={column.key}
              column={boardColumnKey ?? "waiting"}
              ref={boardColumnKey === "you" ? youColumnRef : undefined}
              className={
                focusYou && boardColumnKey === "you"
                  ? "bg-accent-muted ring-2 ring-accent-brand"
                  : undefined
              }
            >
              <div className="flex items-baseline justify-between gap-2">
                <h3 className="text-xs font-semibold uppercase tracking-wider text-text-secondary">
                  {column.title}
                </h3>
                {boardColumnKey === "agent" ? (
                  <span
                    className="text-[10px] font-medium text-text-muted"
                    data-testid="board-wip-with-agent"
                  >
                    {t("board.wip.label", {
                      count: agentCount,
                      max: agentLimit,
                    })}
                  </span>
                ) : null}
              </div>
              <AnimatePresence mode="popLayout">
                <motion.div layout className="space-y-2">
                  {column.cards.map((card: BoardCard) => (
                    <KanbanCard
                      key={card.id}
                      card={card}
                      worktree={
                        worktreeStatuses.data?.find((row) => row.cardId === card.id) ?? null
                      }
                      onOpen={() => navigate({ to: "/board/$cardId", params: { cardId: card.id } })}
                    />
                  ))}
                </motion.div>
              </AnimatePresence>
              {column.cards.length === 0 ? (
                <p className="text-xs text-text-secondary">{t("board.emptyColumn")}</p>
              ) : null}
            </BoardColumn>
          );
        })}
      </div>
      <RemoveWorktreeDialog
        projectId={activeProjectId}
        ask={pendingAsk && pendingAsk.cardId !== dismissedAsk ? pendingAsk : null}
        onClose={() => {
          if (pendingAsk) {
            setDismissedAsk(pendingAsk.cardId);
          }
        }}
      />
    </div>
  );
}
