import type { LucideIcon } from "lucide-react";
import { PanelRightClose, Plus } from "lucide-react";
import { type ReactNode, useId } from "react";
import { useTranslation } from "react-i18next";
import { SideStrip } from "@/presentation/components/side-panel/SideStrip";
import { Button } from "@/presentation/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";
import { PanelTab } from "@/presentation/components/ui/panel-tab";
import { ResizeHandle } from "@/presentation/components/ui/resize-handle";
import { type SideScreen, useWorkbenchStore } from "@/stores/workbenchStore";

export type SideTab = {
  id: string;
  icon: LucideIcon;
  label: string;
  /** What it shows, for the menu. Without it the tab is always there. */
  text?: string;
  count?: number;
  content: () => ReactNode;
};

type SidePanelProps = { screen: SideScreen; tabs: SideTab[] };

const MIN_WIDTH = 260;

/** The panel at the right of a screen. The person picks what is in it. */
export function SidePanel({ screen, tabs }: SidePanelProps) {
  const { t } = useTranslation();
  const body = useId();
  const state = useWorkbenchStore((s) => s.side[screen]);
  const width = useWorkbenchStore((s) => s.sideWidth);
  const setSide = useWorkbenchStore((s) => s.setSide);
  const setSideWidth = useWorkbenchStore((s) => s.setSideWidth);

  const shown = tabs.filter((tab) => !tab.text || state.added.includes(tab.id));
  const others = tabs.filter((tab) => !shown.includes(tab));
  const active = shown.find((tab) => tab.id === state.active) ?? shown[0];
  const open = (id: string) => {
    const fixed = tabs.some((tab) => tab.id === id && !tab.text);
    const added = fixed || state.added.includes(id) ? state.added : [...state.added, id];
    setSide(screen, { open: true, added, active: id });
  };

  const menu =
    others.length > 0 ? (
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button
            size="icon-xs"
            variant="ghost"
            aria-label={t("sidePanel.add")}
            title={t("sidePanel.add")}
          >
            <Plus aria-hidden />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="w-72">
          {others.map(({ id, icon: Icon, label, text }) => (
            <DropdownMenuItem key={id} className="items-start gap-2.5" onSelect={() => open(id)}>
              <Icon className="mt-0.5 text-accent-brand-bright" aria-hidden />
              <span>
                <span className="block text-[13px] font-semibold">{label}</span>
                <span className="block text-xs text-text-secondary">{text}</span>
              </span>
            </DropdownMenuItem>
          ))}
        </DropdownMenuContent>
      </DropdownMenu>
    ) : null;

  if (!state.open) {
    return <SideStrip tabs={shown} onOpen={open} menu={menu} />;
  }
  return (
    <aside
      aria-label={t("sidePanel.label")}
      className="relative flex shrink-0 flex-col border-l border-border-hairline bg-surface-docked/70"
      style={{ width, maxWidth: "60%" }}
      data-testid="side-panel"
    >
      <ResizeHandle
        edge="left"
        label={t("sidePanel.resize")}
        size={width}
        min={MIN_WIDTH}
        max={() => window.innerWidth / 2}
        onResize={setSideWidth}
      />
      <div className="flex h-9 shrink-0 items-center border-b border-border-hairline pr-1.5 pl-0.5">
        <div
          role="tablist"
          aria-label={t("sidePanel.label")}
          className="flex h-full min-w-0 overflow-x-auto overflow-y-hidden"
        >
          {shown.map(({ id, icon: Icon, label, count, text }) => (
            <PanelTab
              key={id}
              label={label}
              detail={count ? String(count) : undefined}
              mark={<Icon className="size-3.5" aria-hidden />}
              active={id === active?.id}
              controls={body}
              testId={`side-tab-${id}`}
              onPick={() => open(id)}
              close={
                text
                  ? {
                      label: t("sidePanel.close", { name: label }),
                      onClose: () =>
                        setSide(screen, { added: state.added.filter((own) => own !== id) }),
                    }
                  : undefined
              }
            />
          ))}
        </div>
        {menu}
        <span className="flex-1" />
        <Button
          size="icon-xs"
          variant="ghost"
          aria-label={t("sidePanel.hide")}
          title={t("sidePanel.hide")}
          onClick={() => setSide(screen, { open: false })}
        >
          <PanelRightClose aria-hidden />
        </Button>
      </div>
      <div id={body} role="tabpanel" className="min-h-0 flex-1 overflow-y-auto" key={active?.id}>
        {active?.content()}
      </div>
    </aside>
  );
}
