import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import { useChangeCardBaseBranch } from "@/application/useCases/worktree/useChangeCardBaseBranch";
import { usePreviewChangeCardBaseBranch } from "@/application/useCases/worktree/usePreviewChangeCardBaseBranch";
import { branchNameFromPickerValue } from "@/domain/git/branchPickerValue";
import { GitBranchPicker } from "@/presentation/components/common/GitBranchPicker";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/presentation/components/ui/dialog";

type CardWorkbenchChangeBaseDialogProps = {
  projectId: string;
  cardId: string;
  currentBaseBranch: string;
  defaultRemote: string;
};

export function CardWorkbenchChangeBaseDialog({
  projectId,
  cardId,
  currentBaseBranch,
  defaultRemote,
}: CardWorkbenchChangeBaseDialogProps) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const [picked, setPicked] = useState<string | null>(null);
  const preview = usePreviewChangeCardBaseBranch(projectId, cardId);
  const changeBase = useChangeCardBaseBranch(projectId, cardId);
  const hubQuery = useProjectsHub();
  const entry = hubQuery.data?.find((row) => row.id === projectId);
  const branches = entry ? [...entry.git.localBranches, ...entry.git.remoteBranches] : [];

  const resolvedBranch = branchNameFromPickerValue(defaultRemote, picked);

  useEffect(() => {
    if (!open || !resolvedBranch) {
      return;
    }
    preview.mutate(resolvedBranch);
  }, [open, resolvedBranch, preview]);

  const onConfirm = async () => {
    if (!resolvedBranch) {
      return;
    }
    await changeBase.mutateAsync({ newBaseBranch: resolvedBranch });
    setOpen(false);
    setPicked(null);
  };

  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger asChild>
        <Button
          type="button"
          size="sm"
          variant="ghost"
          data-testid="card-workbench-change-base-open"
        >
          {t("worktree.changeBase.action")}
        </Button>
      </DialogTrigger>
      <DialogContent data-testid="card-workbench-change-base-dialog">
        <DialogHeader>
          <DialogTitle>{t("worktree.changeBase.title")}</DialogTitle>
        </DialogHeader>
        <p className="text-sm text-text-secondary">
          {t("worktree.changeBase.preview.old", { branch: currentBaseBranch })}
        </p>
        <GitBranchPicker
          branchNames={branches}
          value={picked}
          onValueChange={setPicked}
          placeholderKey="worktree.base.placeholder"
          data-testid="card-workbench-change-base-picker"
        />
        {preview.data ? <ChangeBasePreview data={preview.data} t={t} /> : null}
        <DialogFooter>
          <Button type="button" variant="outline" onClick={() => setOpen(false)}>
            {t("worktree.changeBase.cancel")}
          </Button>
          <Button
            type="button"
            disabled={!resolvedBranch || changeBase.isPending}
            data-testid="card-workbench-change-base-confirm"
            onClick={() => void onConfirm()}
          >
            {t("worktree.changeBase.confirm")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function ChangeBasePreview({
  data,
  t,
}: {
  data: {
    newBaseBranch: string;
    commitsToReplay: string[];
    potentialConflictWarning: boolean;
  };
  t: (key: string, opts?: Record<string, unknown>) => string;
}) {
  return (
    <div
      className="space-y-2 rounded-md border border-border-subtle p-3 text-sm"
      data-testid="card-workbench-change-base-preview"
    >
      <p>{t("worktree.changeBase.preview.new", { branch: data.newBaseBranch })}</p>
      {data.commitsToReplay.length > 0 ? (
        <p>{t("worktree.changeBase.preview.commits", { count: data.commitsToReplay.length })}</p>
      ) : null}
      {data.potentialConflictWarning ? (
        <p className="text-destructive">{t("worktree.changeBase.preview.warning")}</p>
      ) : null}
    </div>
  );
}
