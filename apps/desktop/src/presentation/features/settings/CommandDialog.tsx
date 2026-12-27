import { type ReactNode, useId } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Label } from "@/presentation/components/ui/label";
import { Switch } from "@/presentation/components/ui/switch";

type CommandDialogProps = {
  title: string;
  /** Whether a failure of the command stops the card. */
  stops: { label: string; value: boolean; onChange: (value: boolean) => void };
  ready: boolean;
  onSave: () => void;
  onClose: () => void;
  children: ReactNode;
  testId: string;
};

/** Form of a command: it only exists once it is complete, so here there is a button. */
export function CommandDialog({
  title,
  stops,
  ready,
  onSave,
  onClose,
  children,
  testId,
}: CommandDialogProps) {
  const { t } = useTranslation();
  const id = useId();
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent aria-describedby={undefined} data-testid={testId}>
        <form
          className="space-y-4"
          onSubmit={(event) => {
            event.preventDefault();
            if (ready) {
              onSave();
            }
          }}
        >
          <DialogHeader>
            <DialogTitle>{title}</DialogTitle>
          </DialogHeader>
          {children}
          <div className="flex items-center gap-2.5">
            <Switch id={id} checked={stops.value} onCheckedChange={stops.onChange} />
            <Label htmlFor={id}>{stops.label}</Label>
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={onClose}>
              {t("settings.commands.cancel")}
            </Button>
            <Button type="submit" disabled={!ready} data-testid={`${testId}-save`}>
              {t("settings.commands.save")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
