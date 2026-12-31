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
import { navigateShellHref } from "@/presentation/features/ide/navigateShellHref";
import { shellTabLabel } from "@/presentation/features/ide/shellTabLabel";
import { cn } from "@/presentation/lib/cn";
import { useEditorSplitStore } from "@/stores/editorSplitStore";
import { useIdeStore } from "@/stores/ideStore";
import { useShellTabStore } from "@/stores/shellTabStore";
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
  const tabs = useShellTabStore((s) => s.tabs);
  const activeId = useShellTabStore((s) => s.activeId);
  const closeTab = useShellTabStore((s) => s.close);
  const human = status?.humanId ?? cardId ?? location.search.card ?? "";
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

  const close = (id: string, kind: string) => {
    if (
      kind === "agent" ||
      kind === "diff" ||
      kind === "terminal" ||
      kind === "file" ||
      kind === "journey"
    ) {
      closeToBoard();
    }
    const next = closeTab(id);
    if (next) {
      navigateShellHref(navigate as never, next.href);
    }
  };

  return (
    <div className="flex h-[34px] shrink-0 items-end justify-between border-b border-border-hairline bg-surface-canvas px-1">
      <div
        className="flex h-full min-w-0 items-end gap-0.5 overflow-x-auto"
        data-testid="ide-tab-strip"
      >
        {tabs.map((tab) => {
          const active = tab.id === activeId;
          return (
            <span
              key={tab.id}
              data-testid={`ide-tab-${tab.kind}`}
              className={cn(
                "flex h-[30px] shrink-0 items-center gap-1.5 rounded-t-md px-2.5 text-[11.5px] text-text-muted",
                active &&
                  "h-[31px] border border-b-0 border-border-hairline bg-surface-elevated font-semibold text-text-primary",
              )}
            >
              <button
                type="button"
                className="flex items-center gap-1.5"
                onClick={() => navigateShellHref(navigate as never, tab.href)}
                onDoubleClick={() => {
                  if (tab.kind === "agent") {
                    move("agent");
                  } else if (tab.kind === "diff") {
                    move("diff");
                  } else if (tab.kind === "terminal") {
                    move("terminal");
                  } else if (tab.kind === "board") {
                    move("board");
                  } else if (tab.kind === "file") {
                    move("file");
                  }
                }}
              >
                {tab.kind === "agent" ? (
                  <span className="size-1.5 rounded-full bg-status-emerald" />
                ) : null}
                {tab.kind === "diff" ? <FileDiff className="size-3.5" aria-hidden /> : null}
                {tab.kind === "terminal" ? (
                  <SquareTerminal className="size-3.5" aria-hidden />
                ) : null}
                {tab.kind === "board" ? <Columns3 className="size-3.5" aria-hidden /> : null}
                {shellTabLabel(tab, t, { project: projectName, card: human, files: fileCount })}
              </button>
              <button
                type="button"
                aria-label={t("ide.tab.close")}
                className="text-text-muted"
                onClick={() => close(tab.id, tab.kind)}
              >
                <X className="size-3" aria-hidden />
              </button>
            </span>
          );
        })}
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
