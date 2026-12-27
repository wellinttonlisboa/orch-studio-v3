import { useTranslation } from "react-i18next";
import { useExecuteAssistedExit } from "@/application/useCases/worktree/useExecuteAssistedExit";
import { usePlanAssistedExit } from "@/application/useCases/worktree/usePlanAssistedExit";
import { Button } from "@/presentation/components/ui/button";
import { PanelHeader } from "@/presentation/components/ui/panel-header";

type CardWorkbenchAssistedExitProps = {
  projectId: string;
  cardId: string;
};

export function CardWorkbenchAssistedExit({ projectId, cardId }: CardWorkbenchAssistedExitProps) {
  const { t } = useTranslation();
  const planQuery = usePlanAssistedExit(projectId, cardId);
  const execute = useExecuteAssistedExit(projectId, cardId);
  const plan = planQuery.data ?? execute.data;

  if (!plan) {
    return null;
  }

  const onExecute = () => {
    void execute.mutateAsync(null);
  };

  return (
    <section
      className="space-y-3 rounded-lg border border-border-hairline bg-surface-elevated p-3"
      data-testid="card-workbench-assisted-exit"
    >
      <PanelHeader title={t("worktree.assistedExit.title")} />
      <p className="text-sm text-text-secondary">
        {t("worktree.assistedExit.targetBase", { branch: plan.targetBaseBranch })}
      </p>
      <ul className="space-y-1 text-sm" aria-label={t("worktree.assistedExit.checklistLabel")}>
        <li>
          {plan.cleanWorkingTree
            ? t("worktree.assistedExit.checklist.clean.ok")
            : t("worktree.assistedExit.checklist.clean.no")}
        </li>
        <li>
          {plan.driftBehind > 0
            ? t("worktree.assistedExit.checklist.drift.behind", { count: plan.driftBehind })
            : t("worktree.assistedExit.checklist.drift.ok")}
        </li>
        <li>{t("worktree.assistedExit.checklist.branch", { branch: plan.featureBranch })}</li>
      </ul>
      {plan.blockers.length > 0 ? (
        <div className="space-y-1 text-sm text-destructive" role="alert">
          <p>{t("worktree.assistedExit.blockers", { count: plan.blockers.length })}</p>
          <ul className="list-disc pl-5">
            {plan.blockers.map((blocker) => (
              <li key={blocker.kind}>{t(`worktree.assistedExit.blocker.${blocker.kind}`)}</li>
            ))}
          </ul>
        </div>
      ) : null}
      {plan.prUrl ? (
        <a
          href={plan.prUrl}
          className="text-sm text-primary underline-offset-4 hover:underline"
          data-testid="card-workbench-assisted-exit-pr-link"
        >
          {t("worktree.assistedExit.openPr")}
        </a>
      ) : null}
      {plan.ghCommandPreview ? (
        <pre
          className="overflow-x-auto rounded-md bg-muted p-2 font-mono text-xs"
          data-testid="card-workbench-assisted-exit-gh-preview"
        >
          {plan.ghCommandPreview}
        </pre>
      ) : null}
      <Button
        type="button"
        size="sm"
        disabled={!plan.ready || execute.isPending}
        data-testid="card-workbench-assisted-exit-execute"
        onClick={onExecute}
      >
        {plan.ready ? t("worktree.assistedExit.execute") : t("worktree.assistedExit.notReady")}
      </Button>
    </section>
  );
}
