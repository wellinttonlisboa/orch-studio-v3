import { useRouterState } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useWindowButtonsOverPage } from "@/application/useCases/system/useWindowButtonsOverPage";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { AttentionPopover } from "@/presentation/components/AttentionPopover";
import { CommandPaletteTrigger } from "@/presentation/components/CommandPalette";
import { BrandWordmark } from "@/presentation/components/common/BrandWordmark";
import { ProjectPicker } from "@/presentation/components/ProjectPicker";
import { SideNavToggle } from "@/presentation/components/SideNavToggle";
import { RunActionButton } from "@/presentation/features/actions/RunActionButton";
import { TerminalToggle } from "@/presentation/features/bottom-panel/TerminalToggle";
import { UsagePopover } from "@/presentation/features/usage/UsagePopover";
import { cn } from "@/presentation/lib/cn";

export function TopBar() {
  const { t } = useTranslation();
  const buttonsOverPage = useWindowButtonsOverPage();
  const pathname = useRouterState({ select: (s) => s.location.pathname });
  const { activeProject, activeProjectId, setActiveProjectId } = useActiveProject();
  const sectionLabel =
    pathname === "/"
      ? t("nav.home")
      : (() => {
          const segment = pathname.split("/").filter(Boolean)[0];
          if (!segment) {
            return t("nav.home");
          }
          const navKeyBySegment: Record<string, string> = {
            changes: "nav.changes",
            "merge-requests": "nav.mergeRequests",
          };
          const key = navKeyBySegment[segment] ?? `nav.${segment}`;
          return t(key, { defaultValue: segment });
        })();

  return (
    <header
      className={cn(
        "electron-drag grid h-titlebar shrink-0 grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-center gap-4 border-b border-border-hairline pr-2.5",
        buttonsOverPage ? "pl-window-buttons" : "pl-[max(1rem,env(safe-area-inset-left))]",
      )}
    >
      <h1 className="sr-only">{t("app.title")}</h1>
      <div className="electron-no-drag flex min-w-0 items-center gap-3 text-[13px]">
        <BrandWordmark />
        <span className="h-[18px] w-px shrink-0 bg-border-subtle" aria-hidden />
        {activeProject ? (
          <ProjectPicker active={activeProject} onPick={setActiveProjectId} />
        ) : null}
        <span
          className={
            activeProject
              ? "hidden truncate text-text-muted xl:inline"
              : "truncate font-semibold text-text-primary"
          }
        >
          {sectionLabel}
        </span>
      </div>
      <div className="electron-no-drag">
        <CommandPaletteTrigger />
      </div>
      <div className="electron-no-drag flex items-center justify-end gap-1.5">
        {activeProjectId ? <RunActionButton projectId={activeProjectId} /> : null}
        <UsagePopover />
        {activeProjectId ? <AttentionPopover projectId={activeProjectId} /> : null}
        <span className="h-[18px] w-px shrink-0 bg-border-subtle" aria-hidden />
        <SideNavToggle />
        <TerminalToggle />
      </div>
    </header>
  );
}
