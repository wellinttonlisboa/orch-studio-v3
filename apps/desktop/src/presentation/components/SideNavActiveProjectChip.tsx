import { Link } from "@tanstack/react-router";
import { FolderKanban } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { iconOf } from "@/domain/project/projectIcon";
import { Button, buttonVariants } from "@/presentation/components/ui/button";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/presentation/components/ui/tooltip";
import { cn } from "@/presentation/lib/cn";

export function SideNavActiveProjectChip({ collapsed }: { collapsed: boolean }) {
  const { t } = useTranslation();
  const { projectsQuery, activeProjectId, activeProject } = useActiveProject();

  const name =
    activeProject?.displayName ??
    (projectsQuery.isLoading ? t("state.loading") : t("projects.noneActive"));

  const chipBody = (
    <div
      data-testid="sidebar-active-project-chip"
      className={cn(
        "rounded-md border border-border-hairline bg-surface-1 px-2 py-2",
        collapsed && "flex justify-center px-1.5",
      )}
    >
      {collapsed ? (
        <span className="sr-only">{t("shell.sidebar.activeProject", { name })}</span>
      ) : (
        <p className="flex items-center gap-2 text-xs font-medium text-text-primary" title={name}>
          {activeProject ? <ProjectTile icon={iconOf(activeProject)} size="sm" /> : null}
          <span className="truncate">{name}</span>
        </p>
      )}
      {!collapsed ? (
        <Button variant="outline" size="xs" className="mt-2 w-full" asChild>
          <Link to="/projects" data-testid="sidebar-switch-project">
            {t("shell.sidebar.switchProject")}
          </Link>
        </Button>
      ) : null}
    </div>
  );

  if (collapsed) {
    return (
      <div className="flex justify-center border-b border-border-hairline p-2">
        <Tooltip>
          <TooltipTrigger asChild>
            <Link
              to="/projects"
              aria-label={t("shell.sidebar.switchProject")}
              data-testid="sidebar-switch-project"
              className={buttonVariants({ variant: "outline", size: "icon-sm" })}
            >
              {activeProject ? (
                <ProjectTile icon={iconOf(activeProject)} size="sm" />
              ) : (
                <FolderKanban className="size-4" aria-hidden />
              )}
            </Link>
          </TooltipTrigger>
          <TooltipContent side="right">
            <p className="font-medium">{name}</p>
            <p className="text-text-secondary">{t("shell.sidebar.switchProject")}</p>
          </TooltipContent>
        </Tooltip>
        <span className="sr-only">{activeProjectId ?? t("projects.noneActive")}</span>
      </div>
    );
  }

  return <div className="border-b border-border-hairline p-2">{chipBody}</div>;
}
