import {
  ChevronDown,
  Columns3,
  FolderOpen,
  FolderPlus,
  GitBranch,
  type LucideIcon,
  SquareTerminal,
} from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { ProjectRow } from "@/domain/project/projectRow";
import { Button } from "@/presentation/components/ui/button";
import { ButtonGroup } from "@/presentation/components/ui/button-group";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
import { QuickAsk } from "@/presentation/features/projects/QuickAsk";
import type { ProjectActions } from "@/presentation/features/projects/useProjectActions";

type OpenProjectButtonProps = { row: ProjectRow; actions: ProjectActions };
type Way = { id: string; icon: LucideIcon; go: () => void };

/** Opens a project at its board, or at another place. One that is not prepared is, first. */
export function OpenProjectButton({ row, actions }: OpenProjectButtonProps) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const { project, entry } = row;
  const prepared = entry.layout.initialized;
  const board = () => void actions.open(project.id);
  const prepare = () => void actions.prepareAndOpen(entry);
  const main: Way = prepared
    ? { id: "open", icon: Columns3, go: board }
    : { id: "prepareAndOpen", icon: FolderPlus, go: prepare };
  const ways: Way[] = [
    prepared
      ? { id: "board", icon: Columns3, go: board }
      : { id: "openAsIs", icon: FolderOpen, go: board },
    { id: "git", icon: GitBranch, go: () => void actions.open(project.id, "/git") },
    {
      id: "terminal",
      icon: SquareTerminal,
      go: () => void actions.openTerminal(project.id),
    },
  ];
  return (
    <ButtonGroup>
      <Button
        size="sm"
        variant={prepared ? "docked" : "default"}
        className="text-xs"
        disabled={actions.busy}
        data-testid="hub-project-open"
        onClick={main.go}
      >
        <main.icon aria-hidden />
        {t(`projects.go.${main.id}`)}
      </Button>
      <Popover open={open} onOpenChange={setOpen}>
        <PopoverTrigger asChild>
          <Button
            size="sm"
            variant={prepared ? "docked" : "default"}
            className="px-1.5 has-[>svg]:px-1.5"
            disabled={actions.busy}
            aria-label={t("projects.go.more", { name: project.displayName })}
            data-testid="hub-project-open-more"
          >
            <ChevronDown className="size-3.5" aria-hidden />
          </Button>
        </PopoverTrigger>
        <PopoverContent
          align="end"
          sideOffset={6}
          className="w-[310px] space-y-1.5 rounded-xl p-1.5"
        >
          {prepared ? (
            <QuickAsk project={project} activate={() => actions.activate(project.id)} />
          ) : null}
          <ul>
            {ways.map(({ id, icon: Icon, go }) => (
              <li key={id}>
                <button
                  type="button"
                  className="flex h-[34px] w-full items-center gap-3 rounded-lg px-2.5 text-left text-[13px] hover:bg-surface-interactive focus-visible:bg-surface-interactive focus-visible:outline-none"
                  data-testid={`hub-project-go-${id}`}
                  onClick={() => {
                    setOpen(false);
                    go();
                  }}
                >
                  <Icon className="size-4 shrink-0 text-text-secondary" aria-hidden />
                  {t(`projects.go.${id}`)}
                </button>
              </li>
            ))}
          </ul>
        </PopoverContent>
      </Popover>
    </ButtonGroup>
  );
}
