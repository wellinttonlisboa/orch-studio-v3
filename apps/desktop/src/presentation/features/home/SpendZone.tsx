import { useTranslation } from "react-i18next";
import { useUsageReport } from "@/application/useCases/usage/useUsageReport";
import { hasUsage } from "@/domain/usage/usageReport";
import { HomeZone } from "@/presentation/features/home/HomeZone";
import { NoUsage } from "@/presentation/features/usage/NoUsage";
import { UsageChart } from "@/presentation/features/usage/UsageChart";

/** What the last seven days cost, by agent. */
export function SpendZone() {
  const { t } = useTranslation();
  const report = useUsageReport({ period: "30d", projectId: null }).data;
  if (!report) {
    return null;
  }
  return (
    <HomeZone title={t("usage.chart.cost.day")}>
      {hasUsage(report) ? (
        <UsageChart
          buckets={report.buckets.slice(-7)}
          period="7d"
          metric="cost"
          className="bg-surface-elevated/70"
          untitled
        />
      ) : (
        <NoUsage />
      )}
    </HomeZone>
  );
}
