import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useUsageReport } from "@/application/useCases/usage/useUsageReport";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import {
  hasUsage,
  USAGE_PERIODS,
  type UsageMetric,
  type UsagePeriod,
} from "@/domain/usage/usageReport";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Segmented } from "@/presentation/components/ui/segmented";
import { Spinner } from "@/presentation/components/ui/spinner";
import { CliHistoryNotice } from "@/presentation/features/usage/CliHistoryNotice";
import { ModelUsageTable } from "@/presentation/features/usage/ModelUsageTable";
import { NoUsage } from "@/presentation/features/usage/NoUsage";
import { PlanLimitsSection } from "@/presentation/features/usage/PlanLimitsSection";
import { ProjectUsageBars } from "@/presentation/features/usage/ProjectUsageBars";
import { ProjectUsageTable } from "@/presentation/features/usage/ProjectUsageTable";
import { UsageChart } from "@/presentation/features/usage/UsageChart";
import { UsageGaps } from "@/presentation/features/usage/UsageGaps";
import { UsageTotals } from "@/presentation/features/usage/UsageTotals";
import { useFormats } from "@/presentation/hooks/useFormats";

/** What the agents consumed, and what is left of the plans. */
export function UsageFeature() {
  const { t } = useTranslation();
  const formats = useFormats();
  const { projectsQuery, activeProject, setActiveProjectId } = useActiveProject();
  const [all, setAll] = useState(false);
  const [period, setPeriod] = useState<UsagePeriod>("30d");
  const [metric, setMetric] = useState<UsageMetric>("cost");
  const project = all ? null : activeProject;
  const projectId = project?.id ?? null;
  // Until the projects come, it is not known which one is open.
  const { data: report, error } = useUsageReport({ period, projectId }, !projectsQuery.isPending);
  const history = report?.history;

  return (
    <div className="h-full overflow-y-auto" data-testid="usage" data-workbench>
      <div className="mx-auto max-w-[90rem] space-y-5 p-6">
        <header className="flex flex-wrap items-center justify-between gap-3">
          <h1 className="text-xl font-semibold tracking-tight">{t("usage.title")}</h1>
          <div className="flex flex-wrap gap-3">
            {activeProject ? (
              <Segmented
                label={t("usage.scope.label")}
                options={[
                  { value: "project", label: activeProject.displayName },
                  { value: "all", label: t("usage.scope.all") },
                ]}
                value={all ? "all" : "project"}
                onChange={(own) => setAll(own === "all")}
                data-testid="usage-scope"
              />
            ) : null}
            <Segmented
              label={t("usage.period.label")}
              options={USAGE_PERIODS.map((value) => ({ value, label: t(`usage.period.${value}`) }))}
              value={period}
              onChange={setPeriod}
              data-testid="usage-period"
            />
          </div>
        </header>
        {projectId === null && history?.permission === "not_asked" ? <CliHistoryNotice /> : null}
        <PlanLimitsSection />
        <section className="space-y-3">
          <header className="flex flex-wrap items-center justify-between gap-3">
            <div className="flex flex-wrap items-center gap-x-2.5">
              <h2 className="text-[15px] font-semibold">
                {project ? t("usage.of", { name: project.displayName }) : t("usage.ofAll")}
              </h2>
              {history?.reading ? (
                <p
                  className="flex items-center gap-1.5 text-[13px] text-text-muted"
                  role="status"
                  data-testid="usage-reading"
                >
                  <Spinner className="size-3.5" />
                  {t("usage.history.reading", { count: history.sessions })}
                </p>
              ) : null}
            </div>
            <Segmented
              label={t("usage.metric.label")}
              options={[
                { value: "cost", label: t("usage.metric.cost") },
                { value: "tokens", label: t("usage.metric.tokens") },
              ]}
              value={metric}
              onChange={setMetric}
              data-testid="usage-metric"
            />
          </header>
          {error ? <RequestErrorText error={error} /> : null}
          {report && !hasUsage(report) ? <NoUsage /> : null}
          {report && hasUsage(report) ? (
            <>
              <UsageGaps report={report} />
              <div className="grid gap-3 lg:grid-cols-[minmax(0,1fr)_16rem]">
                <UsageChart buckets={report.buckets} period={period} metric={metric} />
                <UsageTotals report={report} />
              </div>
              <div className="grid items-start gap-3 lg:grid-cols-2 xl:grid-cols-3">
                {projectId ? (
                  <ProjectUsageBars projectId={projectId} report={report} metric={metric} />
                ) : (
                  <div className="xl:col-span-2">
                    <ProjectUsageTable
                      projects={report.projects}
                      withOutside={history?.permission === "allowed"}
                      onOpen={(id) => {
                        setActiveProjectId(id);
                        setAll(false);
                      }}
                    />
                  </div>
                )}
                <ModelUsageTable models={report.models} />
              </div>
              <p className="text-xs text-text-muted">
                {t("usage.prices", { day: formats.isoDay(report.pricesTakenOn) })}
              </p>
            </>
          ) : null}
        </section>
      </div>
    </div>
  );
}
