import { useTranslation } from "react-i18next";
import { useUsageReport } from "@/application/useCases/usage/useUsageReport";
import { sumOf } from "@/domain/usage/usageReport";
import { HomeZone } from "@/presentation/features/home/HomeZone";
import { UsageChart } from "@/presentation/features/usage/UsageChart";

/** What the last seven days cost, by agent. Without any cost the zone is not there. */
export function SpendZone() {
  const { t } = useTranslation();
  const report = useUsageReport({ period: "30d", projectId: null }).data;
  const buckets = report?.buckets.slice(-7) ?? [];
  if (sumOf(buckets.flatMap((day) => day.providers)).costUsd <= 0) {
    return null;
  }
  return (
    <HomeZone title={t("usage.chart.cost.day")} data-testid="home-spend">
      <UsageChart
        buckets={buckets}
        period="7d"
        metric="cost"
        className="bg-surface-elevated/70"
        untitled
      />
    </HomeZone>
  );
}
