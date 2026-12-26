import { useRouterState } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { CommandPaletteTrigger } from "@/presentation/components/CommandPalette";
import { OrchBrandWordmark } from "@/presentation/components/orch/OrchBrandWordmark";
import { UsageQuotasPopover } from "@/presentation/components/UsageQuotasPopover";
import { cn } from "@/presentation/lib/cn";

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
          };
          const key = navKeyBySegment[segment] ?? `nav.${segment}`;
          return t(key, { defaultValue: segment });
        })();
  const workspaceCrumb =
    activeProjectId && activeProject && !onProjectsHub ? activeProject.displayName : sectionLabel;

  return (
    <header
      className={cn(
        "electron-drag flex h-titlebar shrink-0 items-center justify-between border-b border-border-hairline bg-surface-docked px-4 pl-[max(1rem,env(safe-area-inset-left))]",
      )}
    >
      <h1 className="sr-only">{t("app.title")}</h1>
      <div className="electron-no-drag flex min-w-0 items-center gap-2 text-sm">
        <OrchBrandWordmark />
        <span className="text-text-muted" aria-hidden>
          /
        </span>
        <span className="truncate font-medium text-text-secondary">{workspaceCrumb}</span>
        {activeProjectId && activeProject && !onProjectsHub ? (
          <>
            <span className="text-text-muted" aria-hidden>
              /
            </span>
            <span className="truncate text-text-muted">{sectionLabel}</span>
          </>
        ) : null}
      </div>
      <div className="electron-no-drag flex items-center gap-2">
        <UsageQuotasPopover />
        <CommandPaletteTrigger />
      </div>
    </header>
  );
}
