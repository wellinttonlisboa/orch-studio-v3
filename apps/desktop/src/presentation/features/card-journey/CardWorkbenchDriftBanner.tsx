import { useTranslation } from "react-i18next";
import { useSyncWorktreeWithBase } from "@/application/useCases/worktree/useSyncWorktreeWithBase";
import { useWorktreeDrift } from "@/application/useCases/worktree/useWorktreeDrift";
import { Alert, AlertDescription, AlertTitle } from "@/presentation/components/ui/alert";
import { Button } from "@/presentation/components/ui/button";

type CardWorkbenchDriftBannerProps = {
  projectId: string;
  cardId: string;
};

export function CardWorkbenchDriftBanner({ projectId, cardId }: CardWorkbenchDriftBannerProps) {
  const { t } = useTranslation();
  const driftQuery = useWorktreeDrift(projectId, cardId);
  const syncMutation = useSyncWorktreeWithBase(projectId, cardId);

  const drift = driftQuery.data;
  if (!drift) {
    return null;
  }

  const showBehind = drift.behindCount > 0;
  const showDirty = drift.dirtyFiles.length > 0;
  if (!showBehind && !showDirty && !drift.hasConflicts && drift.aheadCount === 0) {
    return null;
  }

  const onSync = (mode: "rebase" | "merge") => {
    void syncMutation.mutateAsync(mode);
  };

  const syncFeedback =
    syncMutation.isSuccess && syncMutation.data
      ? syncMutation.data.kind === "synced"
        ? t("worktree.drift.sync.success")
        : syncMutation.data.kind === "conflicts"
          ? t("worktree.drift.sync.conflicts", { files: syncMutation.data.files.join(", ") })
          : t("worktree.drift.sync.blocked", { reason: syncMutation.data.reason })
      : null;

  return (
    <Alert
      variant={drift.hasConflicts ? "destructive" : "default"}
      className="border-border-subtle bg-surface-elevated"
      data-testid="card-workbench-drift-banner"
    >
      <AlertTitle>{t("worktree.drift.title")}</AlertTitle>
      <AlertDescription className="space-y-2">
        {showBehind ? (
          <p>
            {t("worktree.drift.behind", {
              count: drift.behindCount,
              branch: drift.baseBranch,
            })}
            {drift.offlineFallback ? ` (${t("worktree.drift.offline")})` : null}
          </p>
        ) : null}
        {drift.aheadCount > 0 ? (
          <p>{t("worktree.drift.ahead", { count: drift.aheadCount, branch: drift.baseBranch })}</p>
        ) : null}
        {showDirty ? <p>{t("worktree.drift.dirty", { count: drift.dirtyFiles.length })}</p> : null}
        {drift.hasConflicts ? <p>{t("worktree.drift.conflicts")}</p> : null}
        {syncFeedback ? <p className="text-text-secondary">{syncFeedback}</p> : null}
        {showBehind ? (
          <div className="flex flex-wrap gap-2 pt-1">
            <Button
              type="button"
              size="sm"
              variant="outline"
              disabled={syncMutation.isPending}
              data-testid="card-workbench-drift-rebase"
              onClick={() => onSync("rebase")}
            >
              {t("worktree.drift.sync.rebase")}
            </Button>
            <Button
              type="button"
              size="sm"
              variant="outline"
              disabled={syncMutation.isPending}
              data-testid="card-workbench-drift-merge"
              onClick={() => onSync("merge")}
            >
              {t("worktree.drift.sync.merge")}
            </Button>
          </div>
        ) : null}
      </AlertDescription>
    </Alert>
  );
}
