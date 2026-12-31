import { Columns2, PanelLeft, PanelRight, Search } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useWindowButtonsOverPage } from "@/application/useCases/system/useWindowButtonsOverPage";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { AttentionPopover } from "@/presentation/components/AttentionPopover";
import { useCommandPalette } from "@/presentation/components/commandPaletteContext";
import { ProjectPicker } from "@/presentation/components/ProjectPicker";
import { RunActionButton } from "@/presentation/features/actions/RunActionButton";
import { TerminalToggle } from "@/presentation/features/bottom-panel/TerminalToggle";
import { IdeNewRequestButton } from "@/presentation/features/ide/IdeNewRequestButton";
import { UsagePopover } from "@/presentation/features/usage/UsagePopover";
import { cn } from "@/presentation/lib/cn";
import { useIdeStore } from "@/stores/ideStore";
import { useUiStore } from "@/stores/uiStore";

export function IdeTitleBar() {
  const { t } = useTranslation();
  const buttonsOverPage = useWindowButtonsOverPage();
  const { togglePalette } = useCommandPalette();
  const sidebarOpen = useUiStore((s) => s.sidebarMode) === "expanded";
  const setSidebarMode = useUiStore((s) => s.setSidebarMode);
  const rightOpen = useIdeStore((s) => s.rightOpen);
  const setRightOpen = useIdeStore((s) => s.setRightOpen);
  const { activeProject, activeProjectId, setActiveProjectId } = useActiveProject();

  return (
    <header
      className={cn(
        "electron-drag flex h-[38px] shrink-0 items-center justify-between border-b border-border-hairline bg-surface-elevated pr-3",
        buttonsOverPage ? "pl-window-buttons" : "pl-3",
      )}
    >
      <h1 className="sr-only">{t("app.title")}</h1>
      <div className="electron-no-drag flex items-center gap-2.5">
        <span className="flex items-center gap-1.5 text-[12.5px] font-semibold text-text-primary">
          <span className="grid size-[18px] place-items-center rounded-[5px] bg-accent-brand text-[10px] font-bold text-accent-brand-foreground">
            {t("ide.brand.mark")}
          </span>
          {t("app.title")}
        </span>
        <button
          type="button"
          className="grid size-[26px] place-items-center rounded-md text-text-muted"
          aria-label={t(sidebarOpen ? "shell.nav.collapse" : "shell.nav.expand")}
          aria-expanded={sidebarOpen}
          data-testid="sidebar-mode-toggle"
          onClick={() => setSidebarMode(sidebarOpen ? "rail" : "expanded")}
        >
          <PanelLeft className="size-3.5" aria-hidden />
        </button>
      </div>
      <button
        type="button"
        className="electron-no-drag flex h-[26px] w-[390px] items-center justify-between rounded-md border border-border-hairline bg-surface-canvas px-2 text-[11.5px] text-text-muted"
        aria-label={t("commandPalette.trigger", { shortcut: t("ide.search.shortcut") })}
        data-testid="command-palette-trigger"
        onClick={() => togglePalette("default")}
      >
        <span className="flex items-center gap-1.5">
          <Search className="size-3.5" aria-hidden />
          {t("ide.search.placeholder")}
        </span>
        <kbd className="rounded border border-border-hairline bg-surface-elevated px-1 font-mono text-[10px]">
          {t("ide.search.shortcut")}
        </kbd>
      </button>
      <div className="electron-no-drag flex items-center gap-1.5">
        {activeProject ? (
          <ProjectPicker active={activeProject} onPick={setActiveProjectId} />
        ) : null}
        {activeProjectId ? <RunActionButton projectId={activeProjectId} /> : null}
        <UsagePopover />
        {activeProjectId ? <AttentionPopover projectId={activeProjectId} /> : null}
        <TerminalToggle />
        <IdeNewRequestButton />
        <button
          type="button"
          className="grid size-[26px] place-items-center rounded-md text-text-muted"
          aria-label={t("ide.layout.split")}
          data-testid="ide-layout-split"
        >
          <Columns2 className="size-3.5" aria-hidden />
        </button>
        <button
          type="button"
          className={cn(
            "grid size-[26px] place-items-center rounded-md text-text-muted",
            rightOpen && "border border-accent-brand/40 bg-accent-muted text-accent-brand",
          )}
          aria-label={t("ide.layout.right")}
          aria-pressed={rightOpen}
          data-testid="ide-layout-right"
          onClick={() => setRightOpen(!rightOpen)}
        >
          <PanelRight className="size-3.5" aria-hidden />
        </button>
      </div>
    </header>
  );
}
