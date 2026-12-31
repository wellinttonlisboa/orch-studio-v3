import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useAnswerWorktreeRemoval } from "@/application/useCases/worktree/useAnswerWorktreeRemoval";
import type { WorktreeRemovalAsk } from "@/domain/worktree/worktreeRemovalAsk";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";

type RemoveWorktreeDialogProps = {
  projectId: string;
  ask: WorktreeRemovalAsk | null;
  onClose: () => void;
};

/** Asks before a card worktree is removed. Dirty folders need a destructive confirm. */
export function RemoveWorktreeDialog({ projectId, ask, onClose }: RemoveWorktreeDialogProps) {
  const { t } = useTranslation();
  const answer = useAnswerWorktreeRemoval(projectId);
  const [force, setForce] = useState(false);
  const open = ask !== null;
  const dirty = ask?.dirty ?? false;
  const folder = ask?.path ?? "";

  const keep = async () => {
    if (!ask) {
      return;
    }
    await answer.mutateAsync({ cardId: ask.cardId, choice: "keep", force: false });
    setForce(false);
    onClose();
  };

  const remove = async () => {
    if (!ask) {
      return;
    }
    if (dirty && !force) {
      setForce(true);
      return;
    }
    await answer.mutateAsync({ cardId: ask.cardId, choice: "remove", force: dirty });
    setForce(false);
    onClose();
  };

  return (
    <Dialog open={open} onOpenChange={(next) => !next && onClose()}>
      <DialogContent data-testid="remove-worktree-dialog">
        <DialogHeader>
          <DialogTitle>{t("board.worktree.removeTitle", { path: folder })}</DialogTitle>
          <DialogDescription>
            {dirty ? t("board.worktree.removeDirty") : t("board.worktree.removeClean")}
          </DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button
            variant="outline"
            data-testid="remove-worktree-keep"
            onClick={() => void keep()}
            disabled={answer.isPending}
          >
            {t("board.worktree.keep")}
          </Button>
          <Button
            variant="destructive"
            data-testid="remove-worktree-remove"
            onClick={() => void remove()}
            disabled={answer.isPending}
          >
            {force || !dirty ? t("board.worktree.remove") : t("board.worktree.removeAnyway")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
