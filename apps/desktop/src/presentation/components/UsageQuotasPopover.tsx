import { Link } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useProviderUsageOverview } from "@/application/useCases/providerUsage/useProviderUsageOverview";
import { Button } from "@/presentation/components/ui/button";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";

export function UsageQuotasPopover() {
  const { t } = useTranslation();
  const overview = useProviderUsageOverview("7d");
  const quotas = overview.data?.quotaSnapshots ?? [];
  const spendMicros = (overview.data?.dailySeries ?? []).reduce(
    (sum, day) => sum + day.costUsdMicros,
    0,
  );

  return (
    <Popover>
      <PopoverTrigger asChild>
        <Button
          type="button"
          size="sm"
          variant="outline"
          className="h-8"
          data-testid="usage-quotas-popover"
        >
          {t("topbar.usage.label")}
        </Button>
      </PopoverTrigger>
      <PopoverContent align="end" className="w-80" data-testid="usage-quotas-popover-content">
        <p className="text-sm font-medium">{t("topbar.usage.title")}</p>
        <p className="mt-1 text-xs text-text-secondary">
          {t("topbar.usage.periodSpend", { amount: (spendMicros / 1_000_000).toFixed(2) })}
        </p>
        <ul className="mt-3 max-h-48 space-y-2 overflow-y-auto text-xs">
          {quotas.map((row) => (
            <li key={row.providerId} className="rounded-md border border-border px-2 py-1.5">
              <p className="font-medium">{row.displayName}</p>
              <p className="text-text-secondary">
                {row.status === "unavailable"
                  ? t("topbar.usage.unavailable")
                  : t("topbar.usage.quota", {
                      five: row.window5hUsedPct ?? "—",
                      week: row.windowWeeklyUsedPct ?? "—",
                    })}
              </p>
            </li>
          ))}
        </ul>
        <Button asChild size="sm" variant="link" className="mt-3 px-0">
          <Link to="/settings">{t("topbar.usage.openSettings")}</Link>
        </Button>
      </PopoverContent>
    </Popover>
  );
}
