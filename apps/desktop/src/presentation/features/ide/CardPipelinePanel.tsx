import { useTranslation } from "react-i18next";
import { useStageAgents } from "@/application/useCases/agentProfile/useStageAgents";
import { useCardPipeline } from "@/application/useCases/board/useCardPipeline";
import { useCardTaskPrompts } from "@/application/useCases/cardOrchestration/useCardTaskPrompts";
import type { NextCardActivity } from "@/domain/board/cardReconcile";
import { shortCliName } from "@/domain/ide/shortCliName";
import { SectionHeader } from "@/presentation/components/common/SectionHeader";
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
    <section>
      <SectionHeader
        className="px-0"
        title={t("ide.pipeline.title")}
        meta={t("ide.pipeline.progress", {
          done: data.completed,
          time: pipelineDurationLabel(data.totalDurationMs, i18n.language),
        })}
      />
      <div className="mb-2 flex h-1 overflow-hidden rounded bg-surface-docked">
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
    </section>
  );
}
