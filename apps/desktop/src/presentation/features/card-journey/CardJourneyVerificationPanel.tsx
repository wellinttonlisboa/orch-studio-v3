import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useCardStageHookExecutions } from "@/application/useCases/stageHook/useCardStageHookExecutions";
import { useCardVerificationRuns } from "@/application/useCases/verification/useCardVerificationRuns";
import { useRunVerificationGate } from "@/application/useCases/verification/useRunVerificationGate";
import { useVerificationGates } from "@/application/useCases/verification/useVerificationGates";
import type { CardJourneyStep } from "@/domain/board/cardJourneyStep";
import type { GateOutcome } from "@/domain/verification/gateOutcome";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { PanelHeader } from "@/presentation/components/ui/panel-header";

type CardJourneyVerificationPanelProps = {
  projectId: string;
  cardId: string;
  currentStep: CardJourneyStep;
};

function outcomeVariant(outcome: GateOutcome): "default" | "secondary" | "outline" | "destructive" {
  if (outcome === "passed") {
    return "secondary";
  }
  if (outcome === "blocked" || outcome === "failed" || outcome === "timed_out") {
    return "destructive";
  }
  return "outline";
}

export function CardJourneyVerificationPanel({
  projectId,
  cardId,
  currentStep,
}: CardJourneyVerificationPanelProps) {
  const { t } = useTranslation();
  const gatesQuery = useVerificationGates(projectId, currentStep);
  const runsQuery = useCardVerificationRuns(projectId, cardId, currentStep);
  const hookExecQuery = useCardStageHookExecutions(projectId, cardId, 10);
  const runGate = useRunVerificationGate(projectId, cardId);

  const gates = useMemo(() => (gatesQuery.data ?? []).filter((g) => g.enabled), [gatesQuery.data]);
  const runs = runsQuery.data ?? [];
  const hookExecutions = useMemo(() => {
    const list = hookExecQuery.data ?? [];
    return list.filter((row) => row.stage === currentStep).slice(0, 5);
  }, [hookExecQuery.data, currentStep]);

  return (
    <section
      className="space-y-4 rounded-lg border border-border-hairline bg-surface-2 p-4"
      data-testid="card-journey-verification"
    >
      <PanelHeader
        title={t("cardJourney.verification.title")}
        description={t("cardJourney.verification.subtitle", {
          stage: t(`cardJourney.steps.${currentStep}`),
        })}
      />

      {gatesQuery.isLoading ? (
        <p className="text-sm text-text-secondary">{t("state.loading")}</p>
      ) : gates.length === 0 ? (
        <p className="text-sm text-text-muted">{t("cardJourney.verification.noGates")}</p>
      ) : (
        <ul className="space-y-2">
          {gates.map((gate) => (
            <li
              key={gate.id}
              className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-border-hairline px-3 py-2 text-sm"
              data-testid={`card-verification-gate-${gate.id}`}
            >
              <div className="min-w-0">
                <span className="font-medium">{gate.name}</span>
                <span className="ml-2 font-mono text-xs text-text-muted">{gate.command}</span>
              </div>
              <Button
                type="button"
                size="sm"
                disabled={runGate.isPending}
                data-testid={`card-verification-gate-run-${gate.id}`}
                onClick={() => void runGate.mutateAsync({ gateId: gate.id, stage: currentStep })}
              >
                {t("cardJourney.verification.runGate")}
              </Button>
            </li>
          ))}
        </ul>
      )}

      {runGate.isError ? (
        <p className="text-xs text-destructive" role="alert">
          {t("cardJourney.verification.runError")}
        </p>
      ) : null}

      <div className="space-y-2">
        <h3 className="text-sm font-medium">{t("cardJourney.verification.runsTitle")}</h3>
        {runsQuery.isLoading ? (
          <p className="text-sm text-text-secondary">{t("state.loading")}</p>
        ) : runs.length === 0 ? (
          <p className="text-sm text-text-muted">{t("cardJourney.verification.runsEmpty")}</p>
        ) : (
          <ul className="space-y-3">
            {[...runs].reverse().map((run) => (
              <li
                key={run.runId}
                className="space-y-2 rounded-md border border-border-hairline px-3 py-2 text-sm"
                data-testid={`card-verification-run-${run.runId}`}
              >
                <div className="flex flex-wrap items-center gap-2">
                  <span className="font-mono text-xs text-text-muted">{run.gateId}</span>
                  <Badge variant={outcomeVariant(run.outcome)}>
                    {t(`cardJourney.verification.outcome.${run.outcome}`)}
                  </Badge>
                </div>
                <ol className="space-y-1 border-l border-border-hairline pl-3">
                  {run.attempts.map((attempt) => (
                    <li
                      key={attempt.attemptNumber}
                      className="flex flex-wrap items-center gap-2 text-xs"
                    >
                      <span>
                        {t("cardJourney.verification.attempt", {
                          n: attempt.attemptNumber,
                        })}
                      </span>
                      <Badge variant={outcomeVariant(attempt.outcome)}>
                        {t(`cardJourney.verification.outcome.${attempt.outcome}`)}
                      </Badge>
                      <span className="text-text-muted">{attempt.summaryExcerpt}</span>
                    </li>
                  ))}
                </ol>
              </li>
            ))}
          </ul>
        )}
      </div>

      <div className="space-y-2">
        <h3 className="text-sm font-medium">{t("cardJourney.verification.hooksTitle")}</h3>
        {hookExecQuery.isLoading ? (
          <p className="text-sm text-text-secondary">{t("state.loading")}</p>
        ) : hookExecutions.length === 0 ? (
          <p className="text-sm text-text-muted">{t("cardJourney.verification.hooksEmpty")}</p>
        ) : (
          <ul className="space-y-2 text-sm">
            {hookExecutions.map((row) => (
              <li
                key={`${row.hookId}-${row.executedAtUnixMs}-${row.timing}-${row.durationMs}`}
                className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-border-hairline/60 px-2 py-1.5"
              >
                <span className="font-mono text-xs">{row.hookId}</span>
                <Badge variant={row.succeeded ? "secondary" : "destructive"}>
                  {row.succeeded
                    ? t("cardJourney.verification.hookSucceeded")
                    : t("cardJourney.verification.hookFailed")}
                </Badge>
                <span className="text-xs text-text-muted">
                  {t(`cardJourney.verification.hookTiming.${row.timing}`)}
                </span>
              </li>
            ))}
          </ul>
        )}
      </div>
    </section>
  );
}
