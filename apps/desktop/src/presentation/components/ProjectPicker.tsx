import { useNavigate } from "@tanstack/react-router";
import { ChevronDown, FolderKanban } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useProjectStandings } from "@/application/useCases/projects/useProjectStandings";
import { useProjects } from "@/application/useCases/useProjects";
import type { Project } from "@/domain/project/project";
import { iconOf } from "@/domain/project/projectIcon";
import { Button } from "@/presentation/components/ui/button";
import {
  Command,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
  CommandSeparator,
} from "@/presentation/components/ui/command";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
import { ProjectTile } from "@/presentation/components/ui/project-tile";

type ProjectPickerProps = { active: Project; onPick: (projectId: string) => void };

/** The project in use, which opens the others. */
export function ProjectPicker({ active, onPick }: ProjectPickerProps) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <Button
          size="sm"
          variant="ghost"
          className="min-w-0 shrink gap-2 px-1.5 text-[13px] font-semibold text-text-primary"
          aria-label={t("projects.picker.label", { name: active.displayName })}
          data-testid="project-picker"
        >
          <ProjectTile icon={iconOf(active)} size="sm" />
          <span className="truncate">{active.displayName}</span>
          <ChevronDown className="text-text-muted" aria-hidden />
        </Button>
      </PopoverTrigger>
      <PopoverContent align="start" className="w-80 p-0">
        <PickerList
          active={active}
          onClose={() => setOpen(false)}
          onPick={(id) => {
            setOpen(false);
            onPick(id);
          }}
        />
      </PopoverContent>
    </Popover>
  );
}

function PickerList({ active, onPick, onClose }: ProjectPickerProps & { onClose: () => void }) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const projects = useProjects().data ?? [];
  const standingOf = useProjectStandings();
  const standing = (projectId: string) => {
    const { waiting, working } = standingOf(projectId);
    if (waiting.length > 0) {
      return t("projects.picker.waiting", { count: waiting.length });
    }
    return working.length > 0 ? t("projects.picker.working", { count: working.length }) : null;
  };
  return (
    <Command>
      <CommandInput placeholder={t("projects.picker.search")} />
      <CommandList>
        <CommandEmpty>{t("projects.catalog.noMatches")}</CommandEmpty>
        <CommandGroup>
          {projects.map((project) => (
            <CommandItem
              key={project.id}
              value={`${project.displayName} ${project.id}`}
              aria-current={project.id === active.id ? "true" : undefined}
              onSelect={() => onPick(project.id)}
            >
              <ProjectTile icon={iconOf(project)} size="sm" />
              <span
                className={
                  project.id === active.id
                    ? "min-w-0 flex-1 truncate font-semibold"
                    : "min-w-0 flex-1 truncate"
                }
              >
                {project.displayName}
              </span>
              <span className="text-xs text-text-secondary">{standing(project.id)}</span>
            </CommandItem>
          ))}
        </CommandGroup>
        <CommandSeparator />
        <CommandGroup>
          <CommandItem
            onSelect={() => {
              onClose();
              void navigate({ to: "/projects" });
            }}
          >
            <FolderKanban aria-hidden />
            {t("projects.picker.all")}
          </CommandItem>
        </CommandGroup>
      </CommandList>
    </Command>
  );
}
