import { useTranslation } from "react-i18next";
import { useSaveWorktreeSettings } from "@/application/useCases/worktree/useSaveWorktreeSettings";
import { useWorktreeSettings } from "@/application/useCases/worktree/useWorktreeSettings";

type WorktreeOnCreateChipProps = {
  projectId: string;
};

/** Worktree-on-create toggle that lives in the New card menu. */
export function WorktreeOnCreateChip({ projectId }: WorktreeOnCreateChipProps) {
  const { t } = useTranslation();
  const settings = useWorktreeSettings(projectId);
  const save = useSaveWorktreeSettings(projectId);
  const on = settings.data?.onCreate ?? true;
  return (
    <button
      type="button"
      data-testid="board-worktree-on-create"
      className="flex h-8 w-full items-center justify-between rounded-md px-2 text-left text-[12px] text-text-secondary hover:bg-surface-docked"
      onClick={() =>
        save.mutate({
          onCreate: !on,
          copyOnWrite: settings.data?.copyOnWrite ?? false,
        })
      }
    >
      <span>{on ? t("board.worktree.onCreateOn") : t("board.worktree.onCreateOff")}</span>
    </button>
  );
}
