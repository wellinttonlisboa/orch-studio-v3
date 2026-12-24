import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { RegisterProjectDialog } from "@/presentation/components/RegisterProjectDialog";
import { StartProjectDialog } from "@/presentation/components/StartProjectDialog";
import { Button } from "@/presentation/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";
import { Label } from "@/presentation/components/ui/label";
import { NativeSelect, NativeSelectOption } from "@/presentation/components/ui/native-select";
import { cn } from "@/presentation/lib/cn";

export function SideNavProjectHeader({ collapsed }: { collapsed: boolean }) {
  const { t } = useTranslation();
  const { projectsQuery, activeProjectId, setActiveProjectId } = useActiveProject();
  const [startOpen, setStartOpen] = useState(false);
  const [registerOpen, setRegisterOpen] = useState(false);

  const projects = projectsQuery.data ?? [];

  return (
    <div className={cn("space-y-2 border-b border-border-hairline p-2", collapsed && "px-1.5")}>
      {collapsed ? (
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button
              variant="outline"
              size="icon-sm"
              animatedIcon="folder"
              aria-label={t("projects.activeLabel")}
            />
          </DropdownMenuTrigger>
          <DropdownMenuContent side="right" align="start">
            {projects.map((project) => (
              <DropdownMenuItem key={project.id} onClick={() => setActiveProjectId(project.id)}>
                {project.displayName}
              </DropdownMenuItem>
            ))}
            <DropdownMenuItem onClick={() => setStartOpen(true)}>
              {t("projects.start.open")}
            </DropdownMenuItem>
            <DropdownMenuItem onClick={() => setRegisterOpen(true)}>
              {t("projects.register.open")}
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      ) : (
        <>
          <Label
            htmlFor="side-active-project"
            className="text-[10px] font-semibold uppercase tracking-wider text-text-muted"
          >
            {t("shell.sidebar.projectSwitcher")}
          </Label>
          {projectsQuery.isLoading ? (
            <p className="text-xs text-text-secondary">{t("state.loading")}</p>
          ) : projects.length === 0 ? (
            <p className="text-xs text-text-secondary">{t("projects.noneActive")}</p>
          ) : (
            <NativeSelect
              id="side-active-project"
              size="sm"
              className="w-full"
              value={activeProjectId ?? ""}
              onChange={(event) => setActiveProjectId(event.target.value || null)}
              aria-label={t("projects.activeLabel")}
            >
              {projects.map((project) => (
                <NativeSelectOption key={project.id} value={project.id}>
                  {project.displayName}
                </NativeSelectOption>
              ))}
            </NativeSelect>
          )}
          <Button
            variant="outline"
            size="xs"
            className="w-full"
            animatedIcon="plus"
            onClick={() => setStartOpen(true)}
          >
            {t("projects.start.open")}
          </Button>
          <Button
            variant="ghost"
            size="xs"
            className="w-full"
            animatedIcon="folder"
            onClick={() => setRegisterOpen(true)}
          >
            {t("projects.register.open")}
          </Button>
        </>
      )}
      <StartProjectDialog open={startOpen} onClose={() => setStartOpen(false)} />
      <RegisterProjectDialog open={registerOpen} onClose={() => setRegisterOpen(false)} />
    </div>
  );
}
