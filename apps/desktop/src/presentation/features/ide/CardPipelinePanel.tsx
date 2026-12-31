import { Clock } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useStageAgents } from "@/application/useCases/agentProfile/useStageAgents";
import { useCardPipeline } from "@/application/useCases/board/useCardPipeline";
import { useCardTaskPrompts } from "@/application/useCases/cardOrchestration/useCardTaskPrompts";
import type { NextCardActivity } from "@/domain/board/cardReconcile";
import { shortCliName } from "@/domain/ide/shortCliName";
import { Card } from "@/presentation/components/ui/card";
import { CardPipelineStepRow } from "@/presentation/features/ide/CardPipelineStepRow";
import { pipelineDurationLabel } from "@/presentation/features/ide/pipelineDurationLabel";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useErrorText } from "@/presentation/hooks/useErrorText";

function nextLabelOf(
  activity: NextCardActivity,
  remainingTask: string | null,
  t: (key: string) => string,
): string {
  if (activity.kind === "await_human_gate") {
    return t(nextButtonKey(activity));
  }
  if (
    activity.kind === "record_homolog_deployment" ||
    activity.kind === "complete_homolog_validation" ||
    activity.kind === "promote_to_production" ||
    activity.kind === "record_production_deployment"
  ) {
    return t(nextButtonKey(activity));
  }
  if (remainingTask) {
    return remainingTask;
  }
  return t(`ide.pipeline.activity.${activity.kind}`);
}

function nextButtonKey(activity: NextCardActivity): string {
  if (activity.kind === "await_human_gate") {
    if (activity.gate === "homolog_deploy_validate" || activity.gate === "homolog") {
      return "ide.pipeline.approveHomolog";
    }
    if (activity.gate === "production_deploy" || activity.gate === "production") {
      return "ide.pipeline.approveProduction";
    }
    return "ide.pipeline.approveGate";
  }
  if (
    activity.kind === "record_homolog_deployment" ||
    activity.kind === "complete_homolog_validation"
  ) {
    return "ide.pipeline.approveHomolog";
  }
  if (
    activity.kind === "promote_to_production" ||
    activity.kind === "record_production_deployment"
  ) {
    return "ide.pipeline.approveProduction";
  }
  return "ide.pipeline.openTask";
}

type CardPipelinePanelProps = {
  projectId: string;
  cardId: string;
  onNext: () => void;
};

export function CardPipelinePanel({ projectId, cardId, onNext }: CardPipelinePanelProps) {
  const { t, i18n } = useTranslation();
  const errorText = useErrorText();
  const pipeline = useCardPipeline(projectId, cardId);
  const stageAgents = useStageAgents(projectId).data;
  const tasks = useCardTaskPrompts(projectId, cardId).data ?? [];
  const cliName = useCliName();
  const remainingTask = tasks.find((task) => !task.checked)?.title ?? null;

  if (pipeline.isError) {
    return (
      <p className="text-xs text-destructive" role="alert">
        {errorText(pipeline.error)}
      </p>
    );
  }
  if (!pipeline.data) {
    return <p className="text-xs text-text-muted">{t("state.loading")}</p>;
  }

  const data = pipeline.data;
  const doneWidth = `${(data.completed / 8) * 100}%`;
  const currentWidth = data.current ? "10%" : "0%";

  return (
    <Card className="gap-2 rounded-lg border border-border-hairline bg-surface-elevated p-2.5 shadow-none">
      <div className="flex items-center justify-between text-[10.5px] font-semibold tracking-wide text-text-muted uppercase">
        <span>{t("ide.pipeline.title")}</span>
        <span className="text-accent-brand normal-case">
          {data.current ? t(`ide.pipeline.step.${data.current}`) : t("cardStage.done")}
        </span>
      </div>
      <div className="flex items-center justify-between text-[10.5px] text-text-muted">
        <span>
          <strong className="text-text-primary">
            {t("ide.pipeline.completedLead", { done: data.completed })}
          </strong>{" "}
          {t("ide.pipeline.completedRest")}
        </span>
        <span className="inline-flex items-center gap-1">
          <Clock className="size-2.5" aria-hidden />
          {t("ide.pipeline.total", {
            time: pipelineDurationLabel(data.totalDurationMs, i18n.language),
          })}
        </span>
      </div>
      <div className="flex h-1 overflow-hidden rounded bg-surface-canvas">
        <span className="bg-status-emerald" style={{ width: doneWidth }} />
        <span className="bg-accent-brand" style={{ width: currentWidth }} />
      </div>
      <div>
        {data.steps.map((step) => {
          const planned = stageAgents?.stages.find((row) => row.stage === step.step)?.agent;
          const missing =
            step.actor === null && (step.status === "upcoming" || step.status === "current");
          const actor =
            step.actor ??
            (step.step === "homolog" || step.step === "production"
              ? "you"
              : missing
                ? step.step === "release"
                  ? "release_bot"
                  : (planned?.providerSlug ?? null)
                : null);
          return (
            <CardPipelineStepRow
              key={step.step}
              step={{ ...step, actor }}
              actorLabel={
                actor === "release_bot"
                  ? t("ide.pipeline.releaseBot")
                  : planned?.profileName && !step.actor
                    ? shortCliName(planned.providerSlug, planned.profileName)
                    : actor && actor !== "you"
                      ? shortCliName(actor, cliName(actor))
                      : null
              }
              nextLabel={
                step.status === "current" ? nextLabelOf(data.nextActivity, remainingTask, t) : null
              }
              nextAction={step.status === "current" ? t(nextButtonKey(data.nextActivity)) : null}
              onNext={onNext}
            />
          );
        })}
      </div>
    </Card>
  );
}
