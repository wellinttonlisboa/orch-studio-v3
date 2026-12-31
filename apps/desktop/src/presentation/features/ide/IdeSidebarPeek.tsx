import { useTranslation } from "react-i18next";
import { useUiStore } from "@/stores/uiStore";

export function IdeSidebarPeek() {
  const { t } = useTranslation();
  const sidebarOpen = useUiStore((s) => s.sidebarMode) === "expanded";
  const setSidebarMode = useUiStore((s) => s.setSidebarMode);

  if (sidebarOpen) {
    return null;
  }

  return (
    <div className="group relative z-30 h-full w-3 shrink-0">
      <button
        type="button"
        className="absolute inset-y-0 left-0 z-20 w-3"
        aria-label={t("ide.sidebar.peek")}
        data-testid="workspace-sidebar-peek"
        onClick={() => setSidebarMode("expanded")}
      >
        <span className="absolute top-2 left-0 h-8 w-1.5 rounded-r bg-accent-brand" />
      </button>
      <div className="pointer-events-none absolute bottom-16 left-4 z-40 hidden w-56 rounded-md bg-text-primary px-2.5 py-2 text-[11.5px] text-surface-elevated shadow-lg group-hover:block group-focus-within:block">
        <p className="font-semibold">{t("ide.sidebar.title")}</p>
        <p>{t("ide.sidebar.peekHint")}</p>
        <p className="text-[10.5px] opacity-80">{t("ide.sidebar.peekPin")}</p>
      </div>
    </div>
  );
}
