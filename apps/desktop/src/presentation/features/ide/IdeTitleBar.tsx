import { ArrowLeft, ArrowRight, PanelLeft } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useWindowButtonsOverPage } from "@/application/useCases/system/useWindowButtonsOverPage";
import { BrandWordmark } from "@/presentation/components/common/BrandWordmark";
import { IconButton } from "@/presentation/components/common/IconButton";
import { cn } from "@/presentation/lib/cn";
import { useShellNavStore } from "@/stores/shellNavStore";
import { useUiStore } from "@/stores/uiStore";

type IdeTitleBarProps = {
  onBack: () => void;
  onForward: () => void;
};

/** 36px left titlebar: wordmark, history, and the sidebar toggle. */
export function IdeTitleBar({ onBack, onForward }: IdeTitleBarProps) {
  const { t } = useTranslation();
  const buttonsOverPage = useWindowButtonsOverPage();
  const sidebarOpen = useUiStore((s) => s.sidebarMode) === "expanded";
  const setSidebarMode = useUiStore((s) => s.setSidebarMode);
  const canBack = useShellNavStore((s) => s.canBack());
  const canForward = useShellNavStore((s) => s.canForward());

  return (
    <header
      className={cn(
        "electron-drag flex h-titlebar shrink-0 items-center gap-2 bg-surface-frame pr-2",
        buttonsOverPage ? "pl-window-buttons" : "pl-3.5",
      )}
    >
      <h1 className="sr-only">{t("app.title")}</h1>
      <BrandWordmark />
      <div className="electron-no-drag flex items-center gap-0.5">
        <IconButton
          icon={ArrowLeft}
          label={t("ide.nav.back")}
          data-testid="shell-nav-back"
          dim={!canBack}
          disabled={!canBack}
          onClick={onBack}
        />
        <IconButton
          icon={ArrowRight}
          label={t("ide.nav.forward")}
          data-testid="shell-nav-forward"
          dim={!canForward}
          disabled={!canForward}
          onClick={onForward}
        />
        <IconButton
          icon={PanelLeft}
          label={t(sidebarOpen ? "shell.nav.collapse" : "shell.nav.expand")}
          aria-expanded={sidebarOpen}
          data-testid="sidebar-mode-toggle"
          onClick={() => setSidebarMode(sidebarOpen ? "rail" : "expanded")}
        />
      </div>
    </header>
  );
}
