import { useRouterState } from "@tanstack/react-router";
import { Folder } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { AttentionPopover } from "@/presentation/components/AttentionPopover";
import { CommandPaletteTrigger } from "@/presentation/components/CommandPalette";
import { BrandWordmark } from "@/presentation/components/common/BrandWordmark";
import { UsagePopover } from "@/presentation/features/usage/UsagePopover";

export function TopBar() {
  const { t } = useTranslation();
  const pathname = useRouterState({ select: (s) => s.location.pathname });
  const { activeProject, activeProjectId } = useActiveProject();
  const onProjectsHub = pathname === "/projects" || pathname.startsWith("/projects/");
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
  const workspaceCrumb =
    activeProjectId && activeProject && !onProjectsHub ? activeProject.displayName : sectionLabel;

  return (
    <header className="electron-drag grid h-titlebar shrink-0 grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-center gap-4 border-b border-border-hairline px-4 pl-[max(1rem,env(safe-area-inset-left))]">
      <h1 className="sr-only">{t("app.title")}</h1>
      <div className="electron-no-drag flex min-w-0 items-center gap-3 text-[13px]">
        <BrandWordmark />
        <span className="h-[18px] w-px shrink-0 bg-border-subtle" aria-hidden />
        <span className="flex min-w-0 items-center gap-1.5 font-semibold text-text-primary">
          <Folder className="size-[15px] shrink-0 text-text-secondary" aria-hidden />
          <span className="truncate">{workspaceCrumb}</span>
        </span>
        {activeProjectId && activeProject && !onProjectsHub ? (
          <span className="truncate text-text-muted">{sectionLabel}</span>
        ) : null}
      </div>
      <div className="electron-no-drag">
        <CommandPaletteTrigger />
      </div>
      <div className="electron-no-drag flex items-center justify-end gap-2">
        <UsagePopover />
        {activeProjectId ? <AttentionPopover projectId={activeProjectId} /> : null}
      </div>
    </header>
  );
}
