import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import { useCardWorktreeSpec } from "@/application/useCases/worktree/useCardWorktreeSpec";
import { useChangeCardBaseBranch } from "@/application/useCases/worktree/useChangeCardBaseBranch";
import {
  branchNameFromPickerValue,
  branchPickerDisplayValue,
} from "@/domain/git/branchPickerValue";
import { GitBranchPicker } from "@/presentation/components/orch/GitBranchPicker";
import { Badge } from "@/presentation/components/ui/badge";
import { CardWorkbenchChangeBaseDialog } from "@/presentation/features/card-journey/CardWorkbenchChangeBaseDialog";

type CardWorkbenchGitHeaderProps = {
  projectId: string;
  cardId: string;
};

export function CardWorkbenchGitHeader({ projectId, cardId }: CardWorkbenchGitHeaderProps) {
  const { t } = useTranslation();
  const specQuery = useCardWorktreeSpec(projectId, cardId);
  const changeBase = useChangeCardBaseBranch(projectId, cardId);
  const hubQuery = useProjectsHub();
  const entry = hubQuery.data?.find((row) => row.id === projectId);
  const defaultRemote = entry?.git.defaultRemote ?? "origin";
  const branches = entry ? [...entry.git.localBranches, ...entry.git.remoteBranches] : [];

  const spec = specQuery.data;
  const displayValue = useMemo(() => {
    if (!spec) {
      return null;
    }
    return branchPickerDisplayValue(defaultRemote, spec.baseBranch);
  }, [spec, defaultRemote]);

  const [pendingOverride, setPendingOverride] = useState<string | null>(null);

  if (!spec || !displayValue) {
    return null;
  }

  const onBaseChange = (value: string | null) => {
    setPendingOverride(value);
    const branch = branchNameFromPickerValue(defaultRemote, value);
    if (!branch || branch === spec.baseBranch) {
      return;
    }
    void changeBase.mutateAsync({
      newBaseBranch: branch,
      overrideReason: "card_workbench",
    });
  };

  const policyHint = spec.baseFromPolicy
    ? t("worktree.base.inherited", { branch: `${spec.baseRemote}/${spec.baseBranch}` })
    : t("worktree.base.override", { branch: `${spec.baseRemote}/${spec.baseBranch}` });

  return (
    <div
      className="flex flex-wrap items-center gap-2 border-b border-border-subtle pb-3"
      data-testid="card-workbench-git-header"
    >
      <span className="text-sm text-text-secondary">{t("worktree.base.label")}</span>
      <GitBranchPicker
        branchNames={branches}
        value={pendingOverride ?? displayValue}
        onValueChange={onBaseChange}
        disabled={changeBase.isPending}
        data-testid="card-workbench-base-branch"
        placeholderKey="worktree.base.placeholder"
      />
      <span className="sr-only">{policyHint}</span>
      <Badge variant="outline" data-testid="card-workbench-worktree-status">
        {spec.materialized
          ? t("worktree.status.materialized", { branch: spec.branchName })
          : t("worktree.status.lazy")}
      </Badge>
      <CardWorkbenchChangeBaseDialog
        projectId={projectId}
        cardId={cardId}
        currentBaseBranch={spec.baseBranch}
        defaultRemote={defaultRemote}
      />
    </div>
  );
}
