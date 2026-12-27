import { useTranslation } from "react-i18next";
import { type Terminal, terminalTitle } from "@/domain/terminal/terminal";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";

type CloseTerminalDialogProps = {
  /** The one that would close. Null hides the dialog. */
  terminal: Terminal | null;
  onCancel: () => void;
  onClose: (terminalId: string) => void;
};

/** Asks before a program stops with its terminal. */
export function CloseTerminalDialog({ terminal, onCancel, onClose }: CloseTerminalDialogProps) {
  const { t } = useTranslation();
  const name = terminal ? terminalTitle(terminal) : "";
  return (
    <Dialog open={terminal !== null} onOpenChange={onCancel}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{t("terminal.closeTitle", { name })}</DialogTitle>
          <DialogDescription>{t("terminal.closeText", { name })}</DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button variant="outline" onClick={onCancel}>
            {t("common.cancel")}
          </Button>
          <Button variant="destructive" onClick={() => terminal && onClose(terminal.id)}>
            {t("terminal.closeAction")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
