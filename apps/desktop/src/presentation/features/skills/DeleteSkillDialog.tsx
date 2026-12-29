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

type DeleteSkillDialogProps = {
  /** Nothing while nobody asked. */
  name: string | null;
  onClose: () => void;
  onDelete: () => void;
};

/** Asks before a skill goes away with its files. */
export function DeleteSkillDialog({ name, onClose, onDelete }: DeleteSkillDialogProps) {
  const { t } = useTranslation();
  return (
    <Dialog open={name !== null} onOpenChange={onClose}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{t("skills.deleteTitle", { name: name ?? "" })}</DialogTitle>
          <DialogDescription>{t("skills.deleteText")}</DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button variant="outline" onClick={onClose}>
            {t("common.cancel")}
          </Button>
          <Button variant="destructive" onClick={onDelete}>
            {t("skills.delete")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
