import { useTranslation } from "react-i18next";
import { useSaveWorktreeSettings } from "@/application/useCases/worktree/useSaveWorktreeSettings";
import { useWorktreeSettings } from "@/application/useCases/worktree/useWorktreeSettings";
import { Badge } from "@/presentation/components/ui/badge";

type WorktreeOnCreateChipProps = {
  projectId: string;
};

/** Header chip: Worktree on create ON or OFF. */
export function WorktreeOnCreateChip({ projectId }: WorktreeOnCreateChipProps) {
  const { t } = useTranslation();
  const settings = useWorktreeSettings(projectId);
  const save = useSaveWorktreeSettings(projectId);
  const on = settings.data?.onCreate ?? true;
  return (
    <button
      type="button"
      data-testid="board-worktree-on-create"
      className="inline-flex"
      onClick={() =>
        save.mutate({
          onCreate: !on,
          copyOnWrite: settings.data?.copyOnWrite ?? false,
        })
      }
    >
      <Badge variant={on ? "info" : "outline"} className="text-[11px] font-medium">
        {on ? t("board.worktree.onCreateOn") : t("board.worktree.onCreateOff")}
      </Badge>
    </button>
  );
}
