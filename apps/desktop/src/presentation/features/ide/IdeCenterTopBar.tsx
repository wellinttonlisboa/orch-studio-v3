import { Layers, Search } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useCardJourney } from "@/application/useCases/board/useCardJourney";
import { useCommandPalette } from "@/presentation/components/commandPaletteContext";
import { StageBadge } from "@/presentation/components/common/StageBadge";
import { cn } from "@/presentation/lib/cn";
import { useIdeStore } from "@/stores/ideStore";
import { useShellNavStore } from "@/stores/shellNavStore";
import { useUiStore } from "@/stores/uiStore";

/** Center 36px bar: card title, open-panel count, and ⌘K. */
export function IdeCenterTopBar() {
  const { t } = useTranslation();
  const { togglePalette } = useCommandPalette();
  const panels = useShellNavStore((s) => s.panels);
  const openCount = useShellNavStore((s) => s.openCount());
  const projectId = useUiStore((s) => s.activeProjectId);
  const cardId = useIdeStore((s) => s.selectedCardId);
  const top = panels[panels.length - 1];
  const cardOpen = top?.kind === "card" || top?.kind === "journey" || top?.kind === "file";
  const journey = useCardJourney(projectId, cardOpen ? (top?.cardId ?? cardId) : null).data;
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
        <button
          type="button"
          className="inline-flex h-6 items-center gap-1.5 rounded-md bg-surface-docked px-2 text-[11.5px] font-medium text-text-secondary"
          aria-label={t("ide.panels.open", { count: openCount })}
          data-testid="shell-open-panels"
        >
          <Layers className="size-3" aria-hidden />
          {t("ide.panels.open", { count: openCount })}
          <kbd className="font-sans text-[10px] text-text-muted">{t("ide.panels.shortcut")}</kbd>
        </button>
        <button
          type="button"
          className="inline-flex h-6 items-center gap-1.5 rounded-md px-1.5 text-text-muted hover:bg-surface-docked hover:text-text-secondary"
          aria-label={t("commandPalette.trigger", { shortcut: t("ide.search.shortcut") })}
          data-testid="command-palette-trigger"
          onClick={() => togglePalette("default")}
        >
          <Search className="size-3.5" aria-hidden />
          <kbd className="font-sans text-[10px]">{t("ide.search.shortcut")}</kbd>
        </button>
      </div>
    </div>
  );
}
