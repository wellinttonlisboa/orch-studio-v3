import { PanelLeft } from "lucide-react";
import { useTranslation } from "react-i18next";
import { PanelToggle } from "@/presentation/components/PanelToggle";
import { useUiStore } from "@/stores/uiStore";

/** Shows the names of the menu, or only its icons. */
export function SideNavToggle() {
  const { t } = useTranslation();
  const open = useUiStore((s) => s.sidebarMode) === "expanded";
  const setSidebarMode = useUiStore((s) => s.setSidebarMode);
  return (
    <PanelToggle
      icon={PanelLeft}
      label={t(open ? "shell.nav.collapse" : "shell.nav.expand")}
      open={open}
      onToggle={() => setSidebarMode(open ? "rail" : "expanded")}
      data-testid="sidebar-mode-toggle"
    />
  );
}
