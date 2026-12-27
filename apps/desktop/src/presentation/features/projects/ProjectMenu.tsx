import { useNavigate } from "@tanstack/react-router";
import {
  Archive,
  EllipsisVertical,
  Pencil,
  Pin,
  PinOff,
  Play,
  ShieldCheck,
  SquareTerminal,
  X,
} from "lucide-react";
import { useTranslation } from "react-i18next";
import type { Project } from "@/domain/project/project";
import { Button } from "@/presentation/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";
import type { ProjectActions } from "@/presentation/features/projects/useProjectActions";

type ProjectMenuProps = { project: Project; actions: ProjectActions };

/** What can be done with a project besides opening it. */
export function ProjectMenu({ project, actions }: ProjectMenuProps) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const customize = async (setting?: string) => {
    await actions.activate(project.id);
    await navigate({ to: "/settings", search: { scope: "project", section: "project", setting } });
  };
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button
          size="icon-sm"
          variant="ghost"
          aria-label={t("projects.menu", { name: project.displayName })}
          data-testid="hub-project-overflow"
        >
          <EllipsisVertical aria-hidden />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <DropdownMenuItem onSelect={() => void customize()}>
          <Pencil aria-hidden />
          {t("projects.customize")}
        </DropdownMenuItem>
        <DropdownMenuItem
          onSelect={() => actions.change(project.id, { type: "pin", pinned: !project.favorite })}
        >
          {project.favorite ? <PinOff aria-hidden /> : <Pin aria-hidden />}
          {t(project.favorite ? "projects.unpin" : "projects.pin")}
        </DropdownMenuItem>
        <DropdownMenuItem onSelect={() => void customize("project.actions")}>
          <Play aria-hidden />
          {t("actions.title")}
        </DropdownMenuItem>
        <DropdownMenuItem onSelect={() => actions.openTerminal(project.id)}>
          <SquareTerminal aria-hidden />
          {t("projects.hub.action.terminal")}
        </DropdownMenuItem>
        <DropdownMenuItem onSelect={() => actions.check(project.id)}>
          <ShieldCheck aria-hidden />
          {t("projects.hub.action.doctor")}
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem onSelect={() => actions.archive(project)}>
          <Archive aria-hidden />
          {t("projects.archive")}
        </DropdownMenuItem>
        <DropdownMenuItem variant="destructive" onSelect={() => actions.askToRemove(project)}>
          <X aria-hidden />
          {t("projects.remove")}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
