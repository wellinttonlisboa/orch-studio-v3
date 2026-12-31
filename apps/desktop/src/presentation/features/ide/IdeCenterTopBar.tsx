import { Layers, Search, X } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useCardJourney } from "@/application/useCases/board/useCardJourney";
import { AttentionPopover } from "@/presentation/components/AttentionPopover";
import { useCommandPalette } from "@/presentation/components/commandPaletteContext";
import { ChatIdeModeToggle } from "@/presentation/components/common/ChatIdeModeToggle";
import { IconButton } from "@/presentation/components/common/IconButton";
import { StageBadge } from "@/presentation/components/common/StageBadge";
import { IdeSplitMenu } from "@/presentation/features/ide/IdeSplitMenu";
import { cn } from "@/presentation/lib/cn";
import { useChatIdeModeStore } from "@/stores/chatIdeModeStore";
import { useIdeStore } from "@/stores/ideStore";
import { useShellNavStore } from "@/stores/shellNavStore";
import { useUiStore } from "@/stores/uiStore";

type IdeCenterTopBarProps = {
  onClosePanel: () => void;
};

/** Center 36px bar: card title, Chat | Terminal, Esc, open-panel count, and ⌘K. */
export function IdeCenterTopBar({ onClosePanel }: IdeCenterTopBarProps) {
  const { t } = useTranslation();
  const { togglePalette } = useCommandPalette();
  const panels = useShellNavStore((s) => s.panels);
  const openCount = useShellNavStore((s) => s.openCount());
  const projectId = useUiStore((s) => s.activeProjectId);
  const cardId = useIdeStore((s) => s.selectedCardId);
  const top = panels[panels.length - 1];
  const cardOpen = top?.kind === "card" || top?.kind === "journey" || top?.kind === "file";
  const journey = useCardJourney(projectId, cardOpen ? (top?.cardId ?? cardId) : null).data;
  const mode = useChatIdeModeStore((s) => (cardId ? s.modeOf(cardId) : "chat"));
  const setMode = useChatIdeModeStore((s) => s.setMode);
  const title = journey?.card
    ? t("ide.sidebar.cardTitle", {
        id: journey.card.humanId ?? journey.card.id,
        title: journey.card.title,
      })
    : "";
  const stage = journey?.card ? t(`cardStage.${journey.card.stage}`) : null;

  return (
    <div
      className={cn(
        "electron-drag flex h-titlebar shrink-0 items-center justify-between bg-surface-canvas px-3",
        cardOpen ? "border-b border-border-subtle" : "border-b border-transparent",
      )}
      data-testid="ide-center-topbar"
    >
      <div className="electron-no-drag flex min-w-0 items-center gap-1.5 text-[13px] text-text-muted">
        {cardOpen && title ? (
          <>
            <span className="truncate font-medium text-text-primary">{title}</span>
            {stage ? <StageBadge label={stage} accent /> : null}
          </>
        ) : null}
      </div>
      <div className="electron-no-drag flex shrink-0 items-center gap-1.5">
        {cardOpen && cardId ? (
          <>
            <ChatIdeModeToggle mode={mode} onMode={(next) => setMode(cardId, next)} />
            <IdeSplitMenu />
          </>
        ) : null}
        {cardOpen ? (
          <button
            type="button"
            className="inline-flex h-[22px] items-center gap-1 rounded-[5px] bg-surface-docked px-1.5 text-[11px] text-text-muted"
            aria-label={t("ide.panel.close")}
            data-testid="shell-panel-esc"
            onClick={onClosePanel}
          >
            {t("ide.request.esc")}
            <X className="size-2.5" aria-hidden />
          </button>
        ) : null}
        <button
          type="button"
          className="inline-flex h-6 items-center gap-1.5 rounded-md bg-surface-docked px-2 text-[11.5px] font-medium text-text-secondary"
          aria-label={t("ide.panels.open", { count: openCount })}
          data-testid="shell-open-panels"
        >
          <Layers className="size-3" aria-hidden />
          {t("ide.panels.open", { count: openCount })}
        </button>
        {projectId ? <AttentionPopover projectId={projectId} /> : null}
        <IconButton
          icon={Search}
          label={t("commandPalette.trigger", { shortcut: t("ide.search.shortcut") })}
          data-testid="command-palette-trigger"
          onClick={() => togglePalette("default")}
        />
      </div>
    </div>
  );
}
