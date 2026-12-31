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

type CardGitForcePushDialogProps = {
  open: boolean;
  pending: boolean;
  onCancel: () => void;
  onConfirm: () => void;
};

/** Destructive confirm before a force-push of the card branch. */
export function CardGitForcePushDialog({
  open,
  pending,
  onCancel,
  onConfirm,
}: CardGitForcePushDialogProps) {
  const { t } = useTranslation();
  return (
    <Dialog open={open} onOpenChange={(next) => (!next ? onCancel() : undefined)}>
      <DialogContent data-testid="card-git-force-dialog">
        <DialogHeader>
          <DialogTitle>{t("cardGit.forceTitle")}</DialogTitle>
          <DialogDescription>{t("cardGit.forceText")}</DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button type="button" variant="outline" onClick={onCancel}>
            {t("cardGit.cancel")}
          </Button>
          <Button
            type="button"
            variant="destructive"
            disabled={pending}
            data-testid="card-git-force-confirm"
            onClick={onConfirm}
          >
            {t("cardGit.force")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
