import { useQuery } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { useFeatureScope } from "@/application/useCases/useFeatureScope";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import { ScopeSwitcher } from "@/presentation/components/ui/scope-switcher";

export function QualityFeature() {
  const { t } = useTranslation();
  const { quality } = useGateways();
  const { scope, setScope, activeProjectId, projectLabel, canUseProjectScope } =
    useFeatureScope("quality");
  const isGlobal = scope === "global";

  const summaryQuery = useQuery({
    queryKey: ["quality", "summary", scope, activeProjectId, quality.kind],
    queryFn: () =>
      isGlobal ? quality.getGlobalSummary() : quality.getProjectSummary(activeProjectId ?? ""),
    enabled: isGlobal || Boolean(activeProjectId),
  });

  const metricsQuery = useQuery({
    queryKey: ["quality", "metrics", scope, activeProjectId, quality.kind],
    queryFn: () =>
      isGlobal
        ? quality.listGlobalSessionMetrics()
        : quality.listSessionMetrics(activeProjectId ?? ""),
    enabled: isGlobal || Boolean(activeProjectId),
  });

  const summary = summaryQuery.data;
  const metrics = metricsQuery.data ?? [];

  return (
    <section className="mx-auto max-w-6xl space-y-6">
      <div className="flex flex-wrap items-start justify-between gap-4">
        <PanelHeader
          title={t("quality.section.title")}
          description={t("quality.section.subtitle")}
        />
        <ScopeSwitcher
          scope={scope}
          onScopeChange={setScope}
          projectLabel={projectLabel}
          data-testid="quality-scope-switcher"
        />
      </div>
      {(isGlobal || canUseProjectScope) && summary ? (
        <>
          <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
            <StatCard label={t("quality.stats.runs")} value={String(summary.totalRuns)} />
            <StatCard label={t("quality.stats.tokens")} value={String(summary.totalTokens)} />
            <StatCard
              label={t("quality.stats.cost")}
              value={t("quality.stats.costValue", { value: summary.totalCostUsd.toFixed(4) })}
            />
            <StatCard
              label={t("quality.stats.passRate")}
              value={t("quality.stats.passRateValue", {
                value: (summary.gatePassRate * 100).toFixed(1),
              })}
            />
          </div>
          <QualitySection title={t("quality.breakdown.title")}>
            <ul className="space-y-2 text-sm">
              {summary.byAgentKind.map((row) => (
                <li
                  key={row.agentKindSlug}
                  className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-border-hairline px-3 py-2"
                >
                  <span className="font-medium">{row.agentKindSlug}</span>
                  <span className="text-text-secondary">
                    {t("quality.breakdown.line", {
                      runs: row.runCount,
                      tokens: row.totalTokens,
                      cost: row.totalCostUsd.toFixed(4),
                    })}
                  </span>
                </li>
              ))}
            </ul>
          </QualitySection>
          <QualitySection title={t("quality.metrics.title")}>
            <div className="overflow-x-auto">
              <table className="w-full text-left text-sm">
                <thead>
                  <tr className="border-b border-border-hairline text-text-secondary">
                    <th className="px-2 py-2">{t("quality.metrics.agent")}</th>
                    <th className="px-2 py-2">{t("quality.metrics.cost")}</th>
                    <th className="px-2 py-2">{t("quality.metrics.tokens")}</th>
                    <th className="px-2 py-2">{t("quality.metrics.gate")}</th>
                  </tr>
                </thead>
                <tbody>
                  {[...metrics]
                    .reverse()
                    .slice(0, 20)
                    .map((row) => (
                      <tr key={row.id} className="border-b border-border-hairline/60">
                        <td className="px-2 py-2">{row.agentKindSlug}</td>
                        <td className="px-2 py-2">${row.costUsd.toFixed(4)}</td>
                        <td className="px-2 py-2">
                          {row.inputTokens + row.outputTokens + row.cacheReadTokens}
                        </td>
                        <td className="px-2 py-2">
                          <Badge variant="outline">{t(`quality.gate.${row.gateVerdict}`)}</Badge>
                        </td>
                      </tr>
                    ))}
                </tbody>
              </table>
            </div>
          </QualitySection>
          {!isGlobal && activeProjectId ? (
            <Button asChild variant="outline" size="sm">
              <Link to="/settings" search={{ scope: "project", section: "verifications" }}>
                {t("quality.verifications")}
              </Link>
            </Button>
          ) : null}
        </>
      ) : null}
    </section>
  );
}

function StatCard({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-lg border border-border-hairline bg-surface-2 p-4">
      <p className="text-xs text-text-secondary">{label}</p>
      <p className="text-lg font-medium text-text-primary">{value}</p>
    </div>
  );
}

function QualitySection({
  title,
  children,
}: {
  title: string;
  children: import("react").ReactNode;
}) {
  return (
    <section className="space-y-3 rounded-lg border border-border-hairline bg-surface-2 p-4">
      <h2 className="text-sm font-medium text-text-primary">{title}</h2>
      {children}
    </section>
  );
}
