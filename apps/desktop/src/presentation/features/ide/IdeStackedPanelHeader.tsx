import { X } from "lucide-react";
import { useTranslation } from "react-i18next";
import { ChatIdeModeToggle } from "@/presentation/components/common/ChatIdeModeToggle";
import { IdeSplitMenu } from "@/presentation/features/ide/IdeSplitMenu";
import { useChatIdeModeStore } from "@/stores/chatIdeModeStore";
import { useIdeStore } from "@/stores/ideStore";
import { useShellNavStore } from "@/stores/shellNavStore";

type IdeStackedPanelHeaderProps = {
  onClosePanel: () => void;
};

/** Header of the stacked card panel: Chat | Terminal, split, and Esc. */
export function IdeStackedPanelHeader({ onClosePanel }: IdeStackedPanelHeaderProps) {
  const { t } = useTranslation();
  const cardId = useIdeStore((s) => s.selectedCardId);
  const panels = useShellNavStore((s) => s.panels);
  const top = panels[panels.length - 1];
  const cardOpen = top?.kind === "card" || top?.kind === "journey";
  const mode = useChatIdeModeStore((s) => (cardId ? s.modeOf(cardId) : "chat"));
  const setMode = useChatIdeModeStore((s) => s.setMode);

  return (
    <div
      className="flex h-9 shrink-0 items-center justify-end gap-1.5 border-b border-border-subtle px-3"
      data-testid="shell-panel-header"
    >
      {cardOpen && cardId ? (
        <>
          <ChatIdeModeToggle mode={mode} onMode={(next) => setMode(cardId, next)} />
          <IdeSplitMenu />
        </>
      ) : null}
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
    </div>
  );
}
