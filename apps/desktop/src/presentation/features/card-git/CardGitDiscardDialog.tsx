import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";

type CardGitDiscardDialogProps = {
  open: boolean;
  path: string | null;
  pending: boolean;
  onCancel: () => void;
  onConfirm: () => void;
};

/** Destructive confirm before discarding card worktree changes. */
export function CardGitDiscardDialog({
  open,
  path,
  pending,
  onCancel,
  onConfirm,
}: CardGitDiscardDialogProps) {
  const { t } = useTranslation();
  return (
    <Dialog open={open} onOpenChange={(next) => (!next ? onCancel() : undefined)}>
      <DialogContent data-testid="card-git-discard-dialog">
        <DialogHeader>
          <DialogTitle>{t("cardGit.discardTitle")}</DialogTitle>
          <DialogDescription>
            {path ? t("cardGit.discardFile", { path }) : t("cardGit.discardAll")}
          </DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button type="button" variant="outline" onClick={onCancel}>
            {t("cardGit.cancel")}
          </Button>
          <Button
            type="button"
            variant="destructive"
            disabled={pending}
            data-testid="card-git-discard-confirm"
            onClick={onConfirm}
          >
            {t("cardGit.discard")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
