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

type OpenChecklistDialogProps = {
  /** Questions without an answer. */
  count: number;
  onSeeList: () => void;
  onGoOn: () => void;
  onClose: () => void;
};

/** Asks before the code begins with requirements that nobody confirmed. */
export function OpenChecklistDialog({
  count,
  onSeeList,
  onGoOn,
  onClose,
}: OpenChecklistDialogProps) {
  const { t } = useTranslation();
  return (
    <Dialog open onOpenChange={onClose}>
      <DialogContent data-testid="open-checklist">
        <DialogHeader>
          <DialogTitle>{t("cardChecks.checklist.openTitle", { count })}</DialogTitle>
          <DialogDescription>{t("cardChecks.checklist.openText")}</DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button variant="outline" onClick={onGoOn}>
            {t("cardChecks.checklist.goOn")}
          </Button>
          <Button onClick={onSeeList}>{t("cardChecks.checklist.see")}</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
