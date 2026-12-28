import { useState } from "react";
import { useTranslation } from "react-i18next";
import {
  measureOf,
  tokensOf,
  type UsageMetric,
  type UsagePeriod,
  type UsageReport,
} from "@/domain/usage/usageReport";
import { Segmented } from "@/presentation/components/ui/segmented";
import { CliMark } from "@/presentation/features/usage/CliMark";
import { cliColor } from "@/presentation/features/usage/cliColor";
import { UsageByDay } from "@/presentation/features/usage/UsageByDay";
import { type UsageRow, UsageRows } from "@/presentation/features/usage/UsageRows";
import { useCardRows } from "@/presentation/features/usage/useCardRows";
import { useProjectRows } from "@/presentation/features/usage/useProjectRows";
import { useCliName } from "@/presentation/hooks/useCliName";

const OF_A_PROJECT = ["model", "card", "stage", "day"] as const;
const OF_ALL = ["project", "model", "day"] as const;
type Side = (typeof OF_A_PROJECT)[number] | (typeof OF_ALL)[number];

type UsageBreakdownProps = {
  report: UsageReport;
  period: UsagePeriod;
  metric: UsageMetric;
  projectId: string | null;
  onOpenProject: (projectId: string) => void;
};

/** The same consumption seen from one side at a time. */
export function UsageBreakdown(props: UsageBreakdownProps) {
  const { report, period, metric, projectId, onOpenProject } = props;
  const { t } = useTranslation();
  const cliName = useCliName();
  const sides: readonly Side[] = projectId ? OF_A_PROJECT : OF_ALL;
  const [picked, setPicked] = useState<Side | null>(null);
  const side = picked && sides.includes(picked) ? picked : (sides[0] ?? "model");
  const cards = useCardRows(projectId, report);
  const projects = useProjectRows(report.projects, onOpenProject);
  const nameOf = (own: Side) => t(`usage.by.${own === "day" && period === "24h" ? "hour" : own}`);

  const rows: Record<Exclude<Side, "day">, UsageRow[]> = {
    card: cards,
    project: projects,
    model: report.models.map(({ provider, model, amount }) => ({
      id: `${provider} ${model}`,
      costUsd: amount.costUsd,
      tokens: tokensOf(amount),
      color: cliColor(provider),
      name: (
        <span className="flex items-center gap-2 break-all" title={cliName(provider)}>
          <CliMark slug={provider} />
          {model ?? t("usage.models.unknown", { name: cliName(provider) })}
        </span>
      ),
    })),
    stage: report.stages.map(({ id, amount }) => ({
      id,
      costUsd: amount.costUsd,
      tokens: tokensOf(amount),
      name: t(`cardStage.${id}`),
    })),
  };
  return (
    <section className="space-y-2" data-testid={`usage-by-${side}`}>
      <header className="flex flex-wrap items-center justify-between gap-3">
        <h2 className="text-sm font-semibold">{t("usage.breakdown.title")}</h2>
        <Segmented
          label={t("usage.breakdown.label")}
          options={sides.map((value) => ({ value, label: nameOf(value) }))}
          value={side}
          onChange={setPicked}
          data-testid="usage-breakdown"
        />
      </header>
      {side === "day" ? (
        <UsageByDay buckets={report.buckets} period={period} metric={metric} />
      ) : (
        <UsageRows
          key={side}
          title={nameOf(side)}
          rows={rows[side]}
          metric={metric}
          whole={measureOf(report.total, metric)}
          none={t(side === "stage" ? "usage.stages.none" : "usage.cards.none")}
          withOutside={side === "project" && report.history.permission === "allowed"}
        />
      )}
    </section>
  );
}
