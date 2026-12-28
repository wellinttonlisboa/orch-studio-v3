import type { UsageMetric, UsagePeriod, UsageReport } from "@/domain/usage/usageReport";
import { UsageBreakdown } from "@/presentation/features/usage/UsageBreakdown";
import { UsageByAgent } from "@/presentation/features/usage/UsageByAgent";
import { UsageByKind } from "@/presentation/features/usage/UsageByKind";
import { UsageChart } from "@/presentation/features/usage/UsageChart";
import { UsageFigures } from "@/presentation/features/usage/UsageFigures";
import { UsageHeadline } from "@/presentation/features/usage/UsageHeadline";

type UsageOverviewProps = {
  report: UsageReport;
  period: UsagePeriod;
  metric: UsageMetric;
  projectId: string | null;
  onOpenProject: (projectId: string) => void;
};

/** The total first, then who made it and when, and then the details. */
export function UsageOverview({ report, period, metric, ...scope }: UsageOverviewProps) {
  return (
    <>
      <section className="grid gap-x-9 gap-y-6 lg:grid-cols-[18rem_minmax(0,1fr)]">
        <div className="space-y-5">
          <UsageHeadline report={report} metric={metric} />
          <UsageByAgent report={report} metric={metric} />
        </div>
        <UsageChart buckets={report.buckets} period={period} metric={metric} bare />
      </section>
      <UsageFigures total={report.total} />
      <UsageByKind kinds={report.kinds} metric={metric} />
      <UsageBreakdown report={report} period={period} metric={metric} {...scope} />
    </>
  );
}
