import { ChevronDown, FolderOpen, FolderPlus, GitBranch, Plus } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";

const WAYS = [
  { id: "open", icon: FolderOpen },
  { id: "clone", icon: GitBranch },
  { id: "prepare", icon: FolderPlus },
] as const;

export type AddProjectWay = (typeof WAYS)[number]["id"];

/** Every way to add a project, in one button. */
export function AddProjectMenu({ onPick }: { onPick: (way: AddProjectWay) => void }) {
  const { t } = useTranslation();
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button className="text-[13px]" data-testid="projects-add">
          <Plus aria-hidden />
          {t("projects.hub.addProject")}
          <ChevronDown className="size-3.5" aria-hidden />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-[340px] rounded-xl p-1.5">
        {WAYS.map(({ id, icon: Icon }) => (
          <DropdownMenuItem
            key={id}
            className="gap-3 rounded-lg p-2.5"
            data-testid={`projects-add-${id}`}
            onSelect={() => onPick(id)}
          >
            <span className="grid size-[30px] shrink-0 place-items-center rounded-[9px] bg-accent-muted">
              <Icon className="size-4 text-accent-brand-bright" aria-hidden />
            </span>
            <span className="min-w-0">
              <span className="block text-[13.5px] font-semibold">
                {t(`projects.add.${id}.title`)}
              </span>
              <span className="block text-[12.5px] text-text-muted">
                {t(`projects.add.${id}.text`)}
              </span>
            </span>
          </DropdownMenuItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
