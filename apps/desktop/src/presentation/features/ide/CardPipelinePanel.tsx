import { Clock } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useCardPipeline } from "@/application/useCases/board/useCardPipeline";
import { formatPipelineDuration } from "@/domain/ide/formatPipelineDuration";
import { Card } from "@/presentation/components/ui/card";
import { CardPipelineStepRow } from "@/presentation/features/ide/CardPipelineStepRow";
import { useErrorText } from "@/presentation/hooks/useErrorText";

type CardPipelinePanelProps = {
  projectId: string;
  cardId: string;
  onNext: () => void;
};

export function CardPipelinePanel({ projectId, cardId, onNext }: CardPipelinePanelProps) {
  const { t } = useTranslation();
  const errorText = useErrorText();
  const pipeline = useCardPipeline(projectId, cardId);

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
          {t("ide.pipeline.total", { time: formatPipelineDuration(data.totalDurationMs) })}
        </span>
      </div>
      <div className="flex h-1 overflow-hidden rounded bg-surface-canvas">
        <span className="bg-status-emerald" style={{ width: doneWidth }} />
        <span className="bg-accent-brand" style={{ width: currentWidth }} />
      </div>
      <div>
        {data.steps.map((step) => (
          <CardPipelineStepRow
            key={step.step}
            step={step}
            nextLabel={
              step.status === "current"
                ? t(`ide.pipeline.activity.${data.nextActivity.kind}`)
                : null
            }
            onNext={onNext}
          />
        ))}
      </div>
    </Card>
  );
}
