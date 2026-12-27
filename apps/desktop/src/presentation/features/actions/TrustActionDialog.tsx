import { useTranslation } from "react-i18next";
import { useTrustProjectCommand } from "@/application/useCases/projects/useTrustProjectCommand";
import type { ProjectAction } from "@/domain/projectAction/projectAction";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";

type TrustActionDialogProps = {
  projectId: string;
  /** The one that waits. Null hides the dialog. */
  action: ProjectAction | null;
  onTrusted: () => void;
  onCancel: () => void;
};

/** Shows the whole command that came with the repository before it runs here. */
export function TrustActionDialog({
  projectId,
  action,
  onTrusted,
  onCancel,
}: TrustActionDialogProps) {
  const { t } = useTranslation();
  const trust = useTrustProjectCommand(projectId);
  return (
    <Dialog open={action !== null} onOpenChange={(open) => !open && onCancel()}>
      <DialogContent data-testid="trust-action">
        <DialogHeader>
          <DialogTitle>{t("actions.trustTitle", { name: action?.name })}</DialogTitle>
          <DialogDescription>{t("actions.trustText")}</DialogDescription>
        </DialogHeader>
        <code className="block max-h-60 overflow-auto rounded-lg border border-border-hairline bg-surface-docked p-3 text-[13px] break-all whitespace-pre-wrap">
          {action?.command}
        </code>
        <DialogFooter>
          <Button variant="outline" onClick={onCancel}>
            {t("actions.notNow")}
          </Button>
          <Button
            disabled={trust.isPending}
            onClick={() => action && trust.mutate(action.command, { onSuccess: onTrusted })}
          >
            {t("actions.trust")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
