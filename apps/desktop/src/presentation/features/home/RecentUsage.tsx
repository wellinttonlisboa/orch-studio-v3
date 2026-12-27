import { Link } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { hasUsage, type UsageReport } from "@/domain/usage/usageReport";
import { Button } from "@/presentation/components/ui/button";
import { NoUsage } from "@/presentation/features/usage/NoUsage";
import { UsageChart } from "@/presentation/features/usage/UsageChart";

/** The last days, with the way to the rest. */
export function RecentUsage({ report }: { report: UsageReport }) {
  const { t } = useTranslation();
  if (!hasUsage(report)) {
    return <NoUsage />;
  }
  return (
    <div className="space-y-2">
      <UsageChart buckets={report.buckets} period="7d" metric="cost" />
      <Button asChild size="sm" variant="link" className="px-0">
        <Link to="/usage">{t("usage.popover.open")}</Link>
      </Button>
    </div>
  );
}
