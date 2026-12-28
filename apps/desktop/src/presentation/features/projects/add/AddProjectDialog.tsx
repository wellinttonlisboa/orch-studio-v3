import type { ReactNode } from "react";
import { Dialog, DialogContent } from "@/presentation/components/ui/dialog";

export type AddProjectDialogProps = { open: boolean; onClose: () => void };

/** The window where a project comes in. What is inside begins again each time it opens. */
export function AddProjectDialog({
  open,
  onClose,
  children,
}: AddProjectDialogProps & { children: ReactNode }) {
  return (
    <Dialog open={open} onOpenChange={(next) => !next && onClose()}>
      <DialogContent
        showCloseButton={false}
        className="gap-0 overflow-hidden rounded-2xl border-border-subtle bg-surface-elevated p-0 sm:max-w-md"
      >
        {children}
      </DialogContent>
    </Dialog>
  );
}
