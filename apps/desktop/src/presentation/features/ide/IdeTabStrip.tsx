import { useNavigate, useRouterState } from "@tanstack/react-router";
import { Columns2, Columns3, FileDiff, Plus, SquareTerminal, X } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useCardGitStatus } from "@/application/useCases/cardGit/useCardGitStatus";
import { cn } from "@/presentation/lib/cn";
import { useIdeStore } from "@/stores/ideStore";
import { useUiStore } from "@/stores/uiStore";

export function IdeTabStrip() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const location = useRouterState({
    select: (s) => ({
      pathname: s.location.pathname,
      search: s.location.search as { card?: string },
    }),
  });
  const cardId = useIdeStore((s) => s.selectedCardId);
  const projectId = useUiStore((s) => s.activeProjectId);
  const status = useCardGitStatus(projectId, cardId).data;
  const human = status?.humanId ?? cardId ?? location.search.card ?? "";
  const agentActive =
    location.pathname.startsWith("/board/") || location.pathname.startsWith("/sessions");
  const diffActive = location.pathname.startsWith("/git");
  const boardActive = location.pathname === "/board" || location.pathname === "/board/";
  const fileCount = status?.files.length ?? 0;

  const closeToBoard = () => {
    void navigate({ to: "/board" });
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
          >
            <Columns3 className="size-3.5" aria-hidden />
            {t("nav.board")}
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
      </div>
      <div className="flex items-center gap-1 pb-1">
        <button
          type="button"
          className="grid size-[26px] place-items-center rounded-md text-text-muted"
          aria-label={t("ide.tab.add")}
        >
          <Plus className="size-3.5" aria-hidden />
        </button>
        <button
          type="button"
          className="grid size-[26px] place-items-center rounded-md border border-accent-brand/40 bg-accent-muted text-accent-brand"
          aria-label={t("ide.layout.split")}
        >
          <Columns2 className="size-3.5" aria-hidden />
        </button>
      </div>
    </div>
  );
}
