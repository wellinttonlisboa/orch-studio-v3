import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useProviderUsageOverview } from "@/application/useCases/providerUsage/useProviderUsageOverview";
import type { UsageWindow } from "@/domain/providerUsage/usageWindow";
import { USAGE_WINDOWS } from "@/domain/providerUsage/usageWindow";
import { Button } from "@/presentation/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/presentation/components/ui/card";
import { Empty } from "@/presentation/components/ui/empty";

function microsToUsd(micros: number): string {
  return (micros / 1_000_000).toFixed(2);
}

export function SpendUsageChart() {
  const { t } = useTranslation();
  const [window, setWindow] = useState<UsageWindow>("7d");
  const overview = useProviderUsageOverview(window);
  const series = overview.data?.dailySeries ?? [];
  const hasUsage = series.some((day) => day.costUsdMicros > 0 || day.inputTokens > 0);

  const chart = useMemo(() => {
    const width = 720;
    const height = 200;
    const maxCost = Math.max(1, ...series.map((d) => d.costUsdMicros));
    const barWidth = series.length > 0 ? width / series.length - 8 : width;
    return (
      <svg
        viewBox={`0 0 ${width} ${height}`}
        className="h-48 w-full text-text-secondary"
        role="img"
        aria-label={t("home.usage.chartAria")}
        data-testid="spend-usage-chart"
      >
        {series.map((day, index) => {
          const barHeight = (day.costUsdMicros / maxCost) * (height - 24);
          const x = index * (barWidth + 8) + 4;
          const y = height - barHeight - 12;
          return (
            <g key={day.date}>
              <title>
                {t("home.usage.tooltip", {
                  date: day.date,
                  cost: microsToUsd(day.costUsdMicros),
                  tokens: day.inputTokens + day.outputTokens,
                })}
              </title>
              <rect
                x={x}
                y={y}
                width={barWidth}
                height={barHeight}
                className="fill-foreground/70"
                rx={2}
              />
            </g>
          );
        })}
      </svg>
    );
  }, [series, t]);

  return (
    <Card className="border-border/60 bg-card shadow-md backdrop-blur-md">
      <CardHeader className="flex flex-row items-center justify-between gap-4">
        <CardTitle>{t("home.usage.title")}</CardTitle>
        <div className="flex gap-1 rounded-md border border-border p-1">
          {USAGE_WINDOWS.map((token) => (
            <Button
              key={token}
              type="button"
              size="sm"
              variant={window === token ? "default" : "ghost"}
              data-testid={`spend-usage-range-${token}`}
              onClick={() => setWindow(token)}
            >
              {t(`home.usage.window.${token}`)}
            </Button>
          ))}
        </div>
      </CardHeader>
      <CardContent>
        {overview.isLoading ? (
          <p className="text-sm text-text-secondary">{t("state.loading")}</p>
        ) : null}
        {!overview.isLoading && !hasUsage ? (
          <Empty data-testid="spend-usage-empty">
            <p className="text-sm text-text-secondary">{t("home.usage.empty")}</p>
          </Empty>
        ) : (
          chart
        )}
      </CardContent>
    </Card>
  );
}
