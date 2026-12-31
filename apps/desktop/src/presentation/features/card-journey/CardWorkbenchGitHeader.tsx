import { Link } from "@tanstack/react-router";
import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import { useCardWorktreeSpec } from "@/application/useCases/worktree/useCardWorktreeSpec";
import { useChangeCardBaseBranch } from "@/application/useCases/worktree/useChangeCardBaseBranch";
import { useEnsureCardWorktreeSpec } from "@/application/useCases/worktree/useEnsureCardWorktreeSpec";
import {
  branchNameFromPickerValue,
  branchPickerDisplayValue,
} from "@/domain/git/branchPickerValue";
import { GitBranchPicker } from "@/presentation/components/common/GitBranchPicker";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { CardWorkbenchChangeBaseDialog } from "@/presentation/features/card-journey/CardWorkbenchChangeBaseDialog";
import { useErrorText } from "@/presentation/hooks/useErrorText";

type CardWorkbenchGitHeaderProps = {
  projectId: string;
  cardId: string;
};

export function CardWorkbenchGitHeader({ projectId, cardId }: CardWorkbenchGitHeaderProps) {
  const { t } = useTranslation();
  const errorText = useErrorText();
  const specQuery = useCardWorktreeSpec(projectId, cardId);
  const ensureSpec = useEnsureCardWorktreeSpec(projectId, cardId);
  const changeBase = useChangeCardBaseBranch(projectId, cardId);
  const hubQuery = useProjectsHub();
  const entry = hubQuery.data?.find((row) => row.id === projectId);
  const defaultRemote = entry?.git.defaultRemote ?? "origin";
  const branches = entry ? [...entry.git.localBranches, ...entry.git.remoteBranches] : [];

  const spec = specQuery.data ?? ensureSpec.data;

  useEffect(() => {
    if (!specQuery.isFetched || specQuery.data || !ensureSpec.isIdle) {
      return;
    }
    ensureSpec.mutate({});
  }, [specQuery.isFetched, specQuery.data, ensureSpec.isIdle, ensureSpec.mutate]);

  const displayValue = useMemo(() => {
    if (!spec) {
      return null;
    }
    return branchPickerDisplayValue(defaultRemote, spec.baseBranch);
  }, [spec, defaultRemote]);

  const [pendingOverride, setPendingOverride] = useState<string | null>(null);

  // biome-ignore lint/correctness/useExhaustiveDependencies: clear optimistic picker when server base changes
  useEffect(() => {
    setPendingOverride(null);
  }, [spec?.baseBranch]);

  if (specQuery.isLoading && !spec) {
    return <p className="text-sm text-text-secondary">{t("state.loading")}</p>;
  }

  if (!spec && ensureSpec.isError) {
    return (
      <div className="space-y-2" role="alert">
        <p className="text-sm text-destructive">{errorText(ensureSpec.error)}</p>
        <Button type="button" size="sm" variant="outline" onClick={() => ensureSpec.mutate({})}>
          {t("cardJourney.branch.retry")}
        </Button>
      </div>
    );
  }

  if (!spec || !displayValue) {
    return null;
  }

  const onBaseChange = (value: string | null) => {
    setPendingOverride(value);
    const branch = branchNameFromPickerValue(defaultRemote, value);
    if (!branch || branch === spec.baseBranch) {
      return;
    }
    void changeBase
      .mutateAsync({
        newBaseBranch: branch,
        overrideReason: "card_workbench",
      })
      .then(() => setPendingOverride(null))
      .catch(() => setPendingOverride(null));
  };

  const policyHint = spec.baseFromPolicy
    ? t("worktree.base.inherited", { branch: `${spec.baseRemote}/${spec.baseBranch}` })
    : t("worktree.base.override", { branch: `${spec.baseRemote}/${spec.baseBranch}` });

  return (
    <div className="flex flex-wrap items-center gap-2" data-testid="card-workbench-git-header">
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
      <Button asChild size="sm" variant="outline">
        <Link to="/git" search={{ card: cardId }} data-testid="open-card-git-panel">
          {t("cardGit.openPanel")}
        </Link>
      </Button>
    </div>
  );
}
