import { useNavigate, useRouterState } from "@tanstack/react-router";
import { Columns2, Columns3, FileDiff, Plus, SquareTerminal, X } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { useCardGitStatus } from "@/application/useCases/cardGit/useCardGitStatus";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";
import { cn } from "@/presentation/lib/cn";
import { useEditorSplitStore } from "@/stores/editorSplitStore";
import { useIdeStore } from "@/stores/ideStore";
import { useUiStore } from "@/stores/uiStore";

export function IdeTabStrip() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const location = useRouterState({
    select: (s) => ({
      pathname: s.location.pathname,
      search: s.location.search as { card?: string; path?: string },
    }),
  });
  const cardId = useIdeStore((s) => s.selectedCardId);
  const projectId = useUiStore((s) => s.activeProjectId);
  const { activeProject } = useActiveProject();
  const { terminal } = useGateways();
  const status = useCardGitStatus(projectId, cardId).data;
  const split = useEditorSplitStore((s) => s.split);
  const moveSecondary = useEditorSplitStore((s) => s.moveSecondary);
  const closeSplit = useEditorSplitStore((s) => s.close);
  const human = status?.humanId ?? cardId ?? location.search.card ?? "";
  const agentActive =
    location.pathname.startsWith("/board/") || location.pathname.startsWith("/sessions");
  const diffActive = location.pathname.startsWith("/git");
  const boardActive = location.pathname === "/board" || location.pathname === "/board/";
  const fileActive = location.pathname.startsWith("/file");
  const fileCount = status?.files.length ?? 0;
  const projectName = activeProject?.displayName ?? "";

  const closeToBoard = () => {
    if (projectId && cardId) {
      void terminal.closeCard(projectId, cardId);
    }
    closeSplit(cardId);
    void navigate({ to: "/board" });
  };

  const move = (kind: "agent" | "diff" | "terminal" | "board" | "file") => {
    moveSecondary(cardId, {
      kind,
      cardId,
      path: location.search.path ?? null,
    });
  };

  return (
    <div className="flex h-[34px] shrink-0 items-end justify-between border-b border-border-hairline bg-surface-canvas px-1">
      <div className="flex h-full items-end gap-0.5">
        {cardId ? (
          <span
            className={cn(
              "flex h-[30px] items-center gap-1.5 rounded-t-md px-2.5 text-[11.5px] text-text-muted",
              agentActive &&
                "h-[31px] border border-b-0 border-border-hairline bg-surface-elevated font-semibold text-text-primary",
            )}
          >
            <button
              type="button"
              className="flex items-center gap-1.5"
              onClick={() =>
                void navigate({
                  to: "/board/$cardId",
                  params: { cardId },
                  search: { view: "chat" },
                })
              }
              onDoubleClick={() => move("agent")}
            >
              <span className="size-1.5 rounded-full bg-status-emerald" />
              {t("ide.tab.agent", { id: human })}
            </button>
            <button
              type="button"
              aria-label={t("ide.tab.close")}
              className="text-text-muted"
              onClick={closeToBoard}
            >
              <X className="size-3" aria-hidden />
            </button>
          </span>
        ) : null}
        <span
          className={cn(
            "flex h-[30px] items-center gap-1.5 rounded-t-md px-2.5 text-[11.5px] text-text-muted",
            diffActive &&
              "h-[31px] border border-b-0 border-border-hairline bg-surface-elevated font-semibold text-text-primary",
          )}
        >
          <button
            type="button"
            className="flex items-center gap-1.5"
            onClick={() =>
              void navigate({ to: "/git", search: { card: cardId ?? undefined, file: undefined } })
            }
            onDoubleClick={() => move("diff")}
          >
            <FileDiff className="size-3.5" aria-hidden />
            {t("ide.tab.diffFiles", { count: fileCount })}
          </button>
          <button
            type="button"
            aria-label={t("ide.tab.close")}
            className="text-text-muted"
            onClick={closeToBoard}
          >
            <X className="size-3" aria-hidden />
          </button>
        </span>
        <span className="flex h-[30px] items-center gap-1.5 rounded-t-md px-2.5 text-[11.5px] text-text-muted">
          <button
            type="button"
            className="flex items-center gap-1.5"
            onClick={() => void navigate({ to: "/sessions" })}
            onDoubleClick={() => move("terminal")}
          >
            <SquareTerminal className="size-3.5" aria-hidden />
            {t("ide.tab.terminal")}
          </button>
          <button
            type="button"
            aria-label={t("ide.tab.close")}
            className="text-text-muted"
            onClick={closeToBoard}
          >
            <X className="size-3" aria-hidden />
          </button>
        </span>
        <span
          className={cn(
            "flex h-[30px] items-center gap-1.5 rounded-t-md px-2.5 text-[11.5px] text-text-muted",
            boardActive &&
              "h-[31px] border border-b-0 border-border-hairline bg-surface-elevated font-semibold text-text-primary",
          )}
        >
          <button
            type="button"
            className="flex items-center gap-1.5"
            onClick={() => void navigate({ to: "/board" })}
            onDoubleClick={() => move("board")}
          >
            <Columns3 className="size-3.5" aria-hidden />
            {t("ide.tab.board", { project: projectName })}
          </button>
          <button
            type="button"
            aria-label={t("ide.tab.close")}
            className="text-text-muted"
            onClick={() => void navigate({ to: "/" })}
          >
            <X className="size-3" aria-hidden />
          </button>
        </span>
        {fileActive && location.search.path ? (
          <span className="flex h-[31px] items-center gap-1.5 rounded-t-md border border-b-0 border-border-hairline bg-surface-elevated px-2.5 text-[11.5px] font-semibold text-text-primary">
            <button type="button" onDoubleClick={() => move("file")}>
              {location.search.path.split("/").at(-1)}
            </button>
            <button
              type="button"
              aria-label={t("ide.tab.close")}
              className="text-text-muted"
              onClick={closeToBoard}
            >
              <X className="size-3" aria-hidden />
            </button>
          </span>
        ) : null}
      </div>
      <div className="flex items-center gap-1 pb-1">
        <button
          type="button"
          className="grid size-[26px] place-items-center rounded-md text-text-muted"
          aria-label={t("ide.tab.add")}
        >
          <Plus className="size-3.5" aria-hidden />
        </button>
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <button
              type="button"
              className="grid size-[26px] place-items-center rounded-md border border-accent-brand/40 bg-accent-muted text-accent-brand"
              aria-label={t("ide.layout.split")}
              data-testid="ide-split"
            >
              <Columns2 className="size-3.5" aria-hidden />
            </button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            <DropdownMenuItem
              data-testid="ide-split-right"
              onClick={() => split(cardId, "right", { kind: "diff", cardId, path: null })}
            >
              {t("ide.layout.splitRight")}
            </DropdownMenuItem>
            <DropdownMenuItem
              data-testid="ide-split-down"
              onClick={() => split(cardId, "down", { kind: "diff", cardId, path: null })}
            >
              {t("ide.layout.splitDown")}
            </DropdownMenuItem>
            <DropdownMenuItem data-testid="ide-split-close" onClick={() => closeSplit(cardId)}>
              {t("ide.layout.unsplit")}
            </DropdownMenuItem>
            <DropdownMenuItem data-testid="ide-move-diff" onClick={() => move("diff")}>
              {t("ide.layout.moveDiff")}
            </DropdownMenuItem>
            <DropdownMenuItem data-testid="ide-move-agent" onClick={() => move("agent")}>
              {t("ide.layout.moveAgent")}
            </DropdownMenuItem>
            <DropdownMenuItem data-testid="ide-move-terminal" onClick={() => move("terminal")}>
              {t("ide.layout.moveTerminal")}
            </DropdownMenuItem>
            <DropdownMenuItem data-testid="ide-move-board" onClick={() => move("board")}>
              {t("ide.layout.moveBoard")}
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
    </div>
  );
}
