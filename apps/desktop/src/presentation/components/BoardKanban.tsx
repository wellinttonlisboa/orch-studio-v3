import { useQuery } from "@tanstack/react-query";
import { useNavigate, useSearch } from "@tanstack/react-router";
import { Filter, Kanban, Plus } from "lucide-react";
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
import { canDropBoardCard } from "@/domain/board/boardDrop";
import type { BoardCard } from "@/domain/board/card";
import { CARD_SIZE_ORDER, type CardSize } from "@/domain/board/cardSize";
import {
  COMPOZY_BOARD_COLUMN_ORDER as BOARD_COLUMN_ORDER,
  type CompozyBoardColumn as BoardColumnId,
} from "@/domain/board/compozyBoardColumn";
import { branchNameFromPickerValue } from "@/domain/git/branchPickerValue";
import { CardListItem } from "@/presentation/components/common/CardListItem";
import { EntityPicker, type EntityPickerItem } from "@/presentation/components/common/EntityPicker";
import { GitBranchPicker } from "@/presentation/components/common/GitBranchPicker";
import { ShellEmptyState } from "@/presentation/components/common/ShellEmptyState";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
import { Segmented } from "@/presentation/components/ui/segmented";
import { IdeBoardCard } from "@/presentation/features/board/IdeBoardCard";
import { IdeBoardColumn } from "@/presentation/features/board/IdeBoardColumn";
import { ideBoardCardAction } from "@/presentation/features/board/ideBoardCardAction";
import { RemoveWorktreeDialog } from "@/presentation/features/board/RemoveWorktreeDialog";
import { WorktreeOnCreateChip } from "@/presentation/features/board/WorktreeOnCreateChip";
import { cn } from "@/presentation/lib/cn";
import { useIdeStore } from "@/stores/ideStore";

type BoardView = "list" | "kanban";
type OwnershipFilter = "mine" | "all";

const ACTION_KEY = {
  answer: "board.action.answer",
  commitPr: "board.action.commitPr",
  openTab: "board.action.openTab",
  start: "board.action.start",
  merge: "board.action.merge",
  checks: "board.action.checks",
} as const;

export function BoardKanban() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { focus } = useSearch({ strict: false }) as { focus?: "you" };
  const focusYou = focus === "you";
  const { settings, cardOrchestration } = useGateways();
  const { activeProjectId, activeProject } = useActiveProject();
  const selectedCardId = useIdeStore((s) => s.selectedCardId);
  const settingsQuery = useQuery({
    queryKey: ["settings", "app", settings.kind],
    queryFn: () => settings.getAppSettings(),
  });

  const [view, setView] = useState<BoardView>("kanban");
  const [ownership, setOwnership] = useState<OwnershipFilter>("all");
  const [search, setSearch] = useState("");
  const [labelFilter, setLabelFilter] = useState<string | null>(null);
  const [newTitle, setNewTitle] = useState("");
  const [newCardSize, setNewCardSize] = useState<CardSize>("medium");
  const [newBaseBranch, setNewBaseBranch] = useState<string | null>(null);
  const [collapsed, setCollapsed] = useState<BoardColumnId[]>([]);
  const [createOpen, setCreateOpen] = useState(false);
  const [shown, setShown] = useState<Partial<Record<BoardColumnId, number>>>({});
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

  const cards = [...(projectionQuery.data?.cards ?? [])].sort((left, right) =>
    right.id.localeCompare(left.id),
  );
  const worktreeOf = (cardId: string) =>
    worktreeStatuses.data?.find((row) => row.cardId === cardId) ?? null;

  useEffect(() => {
    if (!focusYou) {
      return;
    }
    setView("kanban");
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
        setCreateOpen(true);
        newTitleRef.current?.focus();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  if (!activeProjectId) {
    return <ShellEmptyState testId="board-empty" icon={Kanban} title={t("projects.noneActive")} />;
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
    setCreateOpen(false);
  };

  const openCard = (card: BoardCard) =>
    navigate({ to: "/board/$cardId", params: { cardId: card.id }, search: { view: "chat" } });

  const runAction = (card: BoardCard) => {
    const action = ideBoardCardAction(card, Boolean(worktreeOf(card.id)));
    if (action === "commitPr" || action === "merge" || action === "checks") {
      void navigate({ to: "/git", search: { card: card.id, file: undefined } });
      return;
    }
    void openCard(card);
  };

  const agentCount = projectionQuery.data?.agentWorkingCount ?? 0;
  const agentLimit = projectionQuery.data?.agentWorkingLimit ?? 2;
  const projectName = activeProject?.displayName ?? activeProjectId;

  const dropOn = (column: BoardColumnId, cardId: string) => {
    const card = cards.find((own) => own.id === cardId);
    if (!card || !canDropBoardCard(card, column) || !activeProjectId) {
      return;
    }
    if (column === "working") {
      void cardOrchestration.startRun(activeProjectId, cardId, {
        prompt: card.title,
        providerSlug: card.agentProfileSlug ?? "claude_code",
        modelId: null,
        reasoningEffort: null,
        permissionCeiling: "approval_required",
      });
    }
    void navigate({
      to: "/board/$cardId",
      params: { cardId },
      search: { view: "chat" },
    });
  };

  const renderCard = (card: BoardCard) => {
    const worktree = worktreeOf(card.id);
    const action = ideBoardCardAction(card, Boolean(worktree));
    const draggable = BOARD_COLUMN_ORDER.some((column) => canDropBoardCard(card, column));
    return (
      <IdeBoardCard
        key={card.id}
        card={card}
        worktree={worktree}
        selected={selectedCardId === card.id}
        draggable={draggable}
        agentLabel={card.agentProfileSlug ?? t("board.card.idle")}
        stateLabel={
          card.needsYouReason
            ? t(`board.needsYou.${card.needsYouReason}`)
            : t(`cardStage.${card.stage}`)
        }
        actionLabel={t(ACTION_KEY[action])}
        onOpen={() => void openCard(card)}
        onAction={() => runAction(card)}
      />
    );
  };

  return (
    <div
      className="flex h-full min-h-0 flex-1 flex-col bg-surface-canvas"
      data-testid="board-kanban"
      data-workbench=""
    >
      <div className="flex h-10 shrink-0 items-center justify-between gap-3 border-b border-border-hairline px-3.5">
        <div className="flex min-w-0 items-center gap-2.5">
          <h2 className="truncate text-[13px] font-semibold">
            {t("board.heading", { project: projectName })}
          </h2>
          <Segmented
            label={t("board.view")}
            value={view}
            onChange={setView}
            data-testid="board-view"
            options={[
              { value: "kanban", label: t("board.view.kanban") },
              { value: "list", label: t("board.view.list") },
            ]}
          />
          <WorktreeOnCreateChip projectId={activeProjectId} />
        </div>
        <div className="flex items-center gap-1.5">
          <Popover>
            <PopoverTrigger asChild>
              <Button
                type="button"
                variant="outline"
                size="xs"
                className="h-[26px] gap-1 px-2 text-[11.5px]"
                data-testid="board-agent-filter"
              >
                <Filter className="size-3" aria-hidden />
                {ownership === "all" ? t("board.filter.allAgents") : t("board.toolbar.mine")}
              </Button>
            </PopoverTrigger>
            <PopoverContent align="end" className="flex w-80 flex-col gap-2 p-3">
              <Input
                ref={searchRef}
                data-testid="board-search"
                value={search}
                onChange={(event) => setSearch(event.target.value)}
                placeholder={t("board.toolbar.searchPlaceholder")}
                aria-label={t("board.toolbar.searchPlaceholder")}
              />
              <div className="flex gap-1">
                <Button
                  type="button"
                  size="xs"
                  variant={ownership === "mine" ? "default" : "outline"}
                  data-testid="board-filter-mine"
                  onClick={() => setOwnership("mine")}
                >
                  {t("board.toolbar.mine")}
                </Button>
                <Button
                  type="button"
                  size="xs"
                  variant={ownership === "all" ? "default" : "outline"}
                  data-testid="board-filter-all"
                  onClick={() => setOwnership("all")}
                >
                  {t("board.toolbar.all")}
                </Button>
              </div>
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
              <p className="text-[11px] text-text-muted" data-testid="board-wip-with-agent">
                {t("board.wip.label", { count: agentCount, max: agentLimit })}
              </p>
              <div className="flex gap-1">
                <Button
                  type="button"
                  size="xs"
                  variant="outline"
                  data-testid="board-toolbar-status"
                  onClick={() => setView("kanban")}
                >
                  {t("board.toolbar.groupStatus")}
                </Button>
                <Button
                  type="button"
                  size="xs"
                  variant="outline"
                  data-testid="board-toolbar-stage"
                  onClick={() => setView("list")}
                >
                  {t("board.toolbar.groupStage")}
                </Button>
              </div>
            </PopoverContent>
          </Popover>
          <Popover open={createOpen} onOpenChange={setCreateOpen}>
            <PopoverTrigger asChild>
              <Button
                type="button"
                size="xs"
                className="h-[26px] gap-1 px-2.5 text-[11.5px]"
                data-testid="board-new-card"
              >
                <Plus className="size-3" aria-hidden />
                {t("board.card.new")}
              </Button>
            </PopoverTrigger>
            <PopoverContent align="end" className="flex w-80 flex-col gap-2 p-3">
              <Input
                ref={newTitleRef}
                data-testid="board-new-card-title"
                value={newTitle}
                onChange={(event) => setNewTitle(event.target.value)}
                placeholder={t("board.card.newPlaceholder")}
                onKeyDown={(event) => {
                  if (event.key === "Enter") {
                    void onCreate();
                  }
                }}
              />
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
              <GitBranchPicker
                branchNames={branchOptions}
                value={newBaseBranch}
                onValueChange={setNewBaseBranch}
                placeholderKey="board.card.baseBranch.label"
                data-testid="board-new-card-base-branch"
              />
              <Button
                data-testid="board-create-card"
                onClick={() => void onCreate()}
                disabled={createCard.isPending}
              >
                {t("board.card.add")}
              </Button>
            </PopoverContent>
          </Popover>
        </div>
      </div>

      {projectionQuery.isLoading ? <p className="p-3 text-sm">{t("state.loading")}</p> : null}
      {projectionQuery.isError ? (
        <p className="p-3 text-sm text-destructive">{t("state.error")}</p>
      ) : null}

      {view === "list" ? (
        <div
          className="flex min-h-0 flex-1 flex-col gap-2 overflow-auto p-3"
          data-testid="board-list"
        >
          {cards.map((card) => (
            <CardListItem
              key={card.id}
              title={t("ide.sidebar.cardTitle", {
                id: card.humanId ?? card.id,
                title: card.title,
              })}
              stage={t(`cardStage.${card.stage}`)}
              detail={
                card.needsYouReason
                  ? t(`board.needsYou.${card.needsYouReason}`)
                  : t(`cardStage.${card.stage}`)
              }
              tone={
                card.boardColumn === "needs_you"
                  ? "amber"
                  : card.boardColumn === "working"
                    ? "green"
                    : "muted"
              }
              selected={selectedCardId === card.id}
              density="list"
              testId="kanban-card"
              onSelect={() => void openCard(card)}
            />
          ))}
        </div>
      ) : (
        <div className="flex min-h-0 min-w-0 flex-1 gap-2.5 overflow-x-auto p-3">
          {BOARD_COLUMN_ORDER.map((column) => {
            const columnCards = cards.filter((card) => (card.boardColumn ?? "waiting") === column);
            const limit = shown[column] ?? 20;
            const visible = columnCards.slice(0, limit);
            const collapsedColumn = collapsed.includes(column);
            return (
              <div
                key={column}
                ref={column === "needs_you" ? youColumnRef : undefined}
                className={cn(
                  collapsedColumn ? "w-10 shrink-0" : "min-w-[7.5rem] flex-1 basis-0",
                  focusYou && column === "needs_you"
                    ? "rounded-lg ring-2 ring-accent-brand"
                    : undefined,
                )}
              >
                <IdeBoardColumn
                  column={column}
                  count={columnCards.length}
                  collapsed={collapsed.includes(column)}
                  onToggle={() =>
                    setCollapsed((own) =>
                      own.includes(column)
                        ? own.filter((item) => item !== column)
                        : [...own, column],
                    )
                  }
                  onDropCard={(cardId) => dropOn(column, cardId)}
                >
                  {visible.map((card) => renderCard(card))}
                  {columnCards.length === 0 ? (
                    <p className="flex flex-1 items-center justify-center px-3 py-8 text-center text-[11.5px] text-text-muted">
                      {t(`board.empty.${column}`)}
                    </p>
                  ) : null}
                  {columnCards.length > visible.length ? (
                    <button
                      type="button"
                      className="px-2 py-1 text-[11.5px] text-accent-brand"
                      data-testid={`board-load-more-${column}`}
                      onClick={() =>
                        setShown((own) => ({ ...own, [column]: (own[column] ?? 20) + 20 }))
                      }
                    >
                      {t("board.loadMore", { loaded: visible.length, total: columnCards.length })}
                    </button>
                  ) : null}
                </IdeBoardColumn>
              </div>
            );
          })}
        </div>
      )}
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
