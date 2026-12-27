import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { SideTab } from "@/presentation/components/side-panel/SidePanel";
import { Button } from "@/presentation/components/ui/button";

type SideStripProps = { tabs: SideTab[]; onOpen: (id: string) => void; menu: ReactNode };

/** What is left of the panel at the right when it is hidden: one button for each tab. */
export function SideStrip({ tabs, onOpen, menu }: SideStripProps) {
  const { t } = useTranslation();
  return (
    <aside
      aria-label={t("sidePanel.label")}
      className="flex w-10 shrink-0 flex-col items-center gap-1 border-l border-border-hairline bg-surface-docked/70 py-1.5"
      data-testid="side-strip"
    >
      {tabs.map(({ id, icon: Icon, label }) => (
        <Button
          key={id}
          size="icon-sm"
          variant="ghost"
          aria-label={label}
          title={label}
          onClick={() => onOpen(id)}
        >
          <Icon aria-hidden />
        </Button>
      ))}
      {menu}
    </aside>
  );
}
