import { type KeyboardEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import { marksUntil } from "@/domain/usage/chartScale";
import {
  measureOf,
  sumOf,
  type UsageBucket,
  type UsageMetric,
  type UsagePeriod,
} from "@/domain/usage/usageReport";
import { CliMark } from "@/presentation/features/usage/CliMark";
import { byCli } from "@/presentation/features/usage/cliColor";
import { UsageCard } from "@/presentation/features/usage/UsageCard";
import { UsageChartColumn } from "@/presentation/features/usage/UsageChartColumn";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";
import { cn } from "@/presentation/lib/cn";

/** Names below the chart, however long the period is. */
const MOST_NAMES = 6;

type UsageChartProps = {
  buckets: UsageBucket[];
  period: UsagePeriod;
  metric: UsageMetric;
  className?: string;
  /** Without a frame and without the names of the colors, when they are beside it. */
  bare?: boolean;
};

/** Consumption along the period, a column for each day or hour and a color for each CLI. */
export function UsageChart({ buckets, period, metric, className, bare }: UsageChartProps) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const formats = useFormats();
  const [looked, setLooked] = useState<number | null>(null);
  const hourly = period === "24h";
  const nameOf = (bucket: UsageBucket) =>
    (hourly ? formats.time : formats.day)(bucket.startsAtUnixMs);
  const write = metric === "cost" ? formats.usd : formats.compact;
  const clis = [...new Set(buckets.flatMap((own) => own.providers.map(({ id }) => id)))];
  clis.sort(byCli);
  const totals = buckets.map((own) => measureOf(sumOf(own.providers), metric));
  const marks = marksUntil(Math.max(0, ...totals));
  const top = marks.at(-1) ?? 1;
  const everyName = Math.max(1, Math.ceil(buckets.length / MOST_NAMES));
  const bucket = looked === null ? undefined : buckets[looked];

  const walk = (event: KeyboardEvent) => {
    const step = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    if (step) {
      event.preventDefault();
      const from = looked ?? (step > 0 ? -1 : buckets.length);
      setLooked(Math.min(buckets.length - 1, Math.max(0, from + step)));
    } else if (event.key === "Escape") {
      setLooked(null);
    }
  };

  return (
    <UsageCard
      className={className}
      bare={bare}
      title={t(`usage.chart.${metric}.${hourly ? "hour" : "day"}`)}
      aside={
        bare ? null : (
          <ul className="flex flex-wrap gap-x-4 gap-y-1 text-xs text-text-secondary">
            {clis.map((slug) => (
              <li key={slug} className="flex items-center gap-1.5">
                <CliMark slug={slug} />
                {cliName(slug)}
              </li>
            ))}
          </ul>
        )
      }
      data-testid="usage-chart"
    >
      <div className="flex min-h-56 flex-1 gap-3 pt-2 text-xs text-text-muted tabular-nums">
        <div className="flex flex-col-reverse justify-between pb-6 text-right" aria-hidden>
          {marks.map((mark) => (
            <span key={mark} className="-my-2 leading-4">
              {write(mark)}
            </span>
          ))}
        </div>
        {/* biome-ignore lint/a11y/useSemanticElements: a chart is not a set of fields */}
        <div
          role="group"
          // biome-ignore lint/a11y/noNoninteractiveTabindex: the arrows walk along the columns
          tabIndex={0}
          aria-label={t("usage.chart.label")}
          className="relative min-w-0 flex-1 rounded-sm"
          onKeyDown={walk}
          onBlur={() => setLooked(null)}
          onPointerLeave={() => setLooked(null)}
        >
          <div className="absolute inset-x-0 top-0 bottom-6" aria-hidden>
            {marks.map((mark) => (
              <div
                key={mark}
                className="absolute inset-x-0 border-t border-border-hairline"
                style={{ bottom: `${(mark / top) * 100}%` }}
              />
            ))}
          </div>
          <div className="relative flex h-full">
            {buckets.map((own, place) => (
              <UsageChartColumn
                key={own.startsAtUnixMs}
                bucket={own}
                clis={clis}
                metric={metric}
                top={top}
                name={(buckets.length - 1 - place) % everyName === 0 ? nameOf(own) : null}
                looked={place === looked}
                onLook={() => setLooked(place)}
              />
            ))}
          </div>
          {bucket && looked !== null ? (
            <div
              role="status"
              data-testid="usage-chart-tip"
              className={cn(
                "pointer-events-none absolute top-0 z-10 min-w-44 rounded-lg border border-border-subtle bg-surface-elevated px-3 py-2 shadow-lg",
                looked < buckets.length / 2 ? "ml-3" : "-ml-3 -translate-x-full",
              )}
              style={{ left: `${((looked + 0.5) / buckets.length) * 100}%` }}
            >
              <p className="font-semibold text-text-primary">
                {nameOf(bucket)} · {write(totals[looked] ?? 0)}
              </p>
              {clis.map((slug) => {
                const part = bucket.providers.find((own) => own.id === slug);
                return part ? (
                  <p key={slug} className="mt-1 flex items-center gap-1.5 text-text-secondary">
                    <CliMark slug={slug} />
                    <span className="flex-1">{cliName(slug)}</span>
                    <span className="text-text-primary">
                      {write(measureOf(part.amount, metric))}
                    </span>
                  </p>
                ) : null;
              })}
            </div>
          ) : null}
        </div>
      </div>
    </UsageCard>
  );
}
