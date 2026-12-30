import { Link } from "@tanstack/react-router";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useUsageReport } from "@/application/useCases/usage/useUsageReport";
import { byProvider, measureOf, tokensOf, type UsageMetric } from "@/domain/usage/usageReport";
import { usageTodayIsEmpty } from "@/domain/usage/usageTodayByProject";
import { CliLogo } from "@/presentation/components/CliLogo";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { monotonePath } from "@/presentation/features/home/monotonePath";
import { cliColor } from "@/presentation/features/usage/cliColor";
import { UsagePeriodEmpty } from "@/presentation/features/usage/UsagePeriodEmpty";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";
import { cn } from "@/presentation/lib/cn";

const WIDTH = 1134;
const HEIGHT = 128;
const LEFT = 48;
const RIGHT = 1133;
const TOP = 22;
const BASE = 105;

function sparkPoints(values: number[], width: number, height: number): { x: number; y: number }[] {
  if (values.length === 0) {
    return [];
  }
  const max = Math.max(...values, 0.0001);
  const inset = 3;
  const span = width - inset * 2;
  return values.map((value, index) => ({
    x: values.length === 1 ? width / 2 : inset + (index / (values.length - 1)) * span,
    y: height - (value / max) * (height - 4) - 2,
  }));
}

function spark(values: number[], width: number, height: number): string {
  return sparkPoints(values, width, height)
    .map((point, index) => `${index === 0 ? "M" : "L"} ${point.x.toFixed(1)} ${point.y.toFixed(1)}`)
    .join(" ");
}

function ceilingOf(peak: number, metric: UsageMetric): number {
  if (metric === "cost") {
    if (peak <= 0.2) {
      return 0.2;
    }
    const step = peak <= 1 ? 0.1 : peak <= 5 ? 0.5 : 1;
    return Math.ceil(peak / step) * step;
  }
  if (peak <= 200_000) {
    return 200_000;
  }
  const step = 50_000;
  return Math.ceil(peak / step) * step;
}

const DAY_HOURS = 24;

function xOfHour(hour: number): number {
  return LEFT + (Math.min(Math.max(hour, 0), DAY_HOURS) / DAY_HOURS) * (RIGHT - LEFT);
}

function yOf(value: number, ceiling: number): number {
  return BASE - (value / ceiling) * (BASE - TOP);
}

/** Cost and tokens of today, with a cumulative line for each agent. */
export function UsageTodayZone({ projectId }: { projectId: string | null }) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const formats = useFormats();
  const [metric, setMetric] = useState<UsageMetric>("cost");
  const today = useUsageReport({ period: "today", projectId }).data;
  const week = useUsageReport({ period: "7d", projectId }).data;
  if (!today) {
    return null;
  }
  const agents =
    today.providers.length > 0
      ? [...today.providers].sort(
          (left, right) => measureOf(right.amount, metric) - measureOf(left.amount, metric),
        )
      : byProvider(today.buckets, metric);
  const weekCosts = (week?.buckets ?? []).map((bucket) =>
    bucket.providers.reduce((sum, own) => sum + own.amount.costUsd, 0),
  );
  const weekEnd = sparkPoints(weekCosts, 100, 22).at(-1);
  const hours = today.buckets;
  const series = agents.map((agent) => {
    let sum = 0;
    return {
      id: agent.id,
      points: hours.map((bucket) => {
        const found = bucket.providers.find((own) => own.id === agent.id);
        sum += found ? measureOf(found.amount, metric) : 0;
        return sum;
      }),
    };
  });
  const peak = Math.max(...series.flatMap((own) => own.points), 0);
  const ceiling = ceilingOf(peak, metric);
  const mid = ceiling / 2;
  const totalCost = today.total.costUsd;
  const hourMarks = [0, 6, 12, 18];
  const midnight = new Date();
  midnight.setHours(0, 0, 0, 0);
  const nowHour = (Date.now() - midnight.getTime()) / 3_600_000;
  const lastX = xOfHour(nowHour);
  const axis = (value: number) =>
    metric === "cost" ? formats.usd(value) : formats.shortCount(value);
  return (
    <HomeZone
      title={t("home.usageToday.title")}
      aside={
        <div className="flex items-center gap-4">
          <div className="flex items-center gap-2" title={t("home.usageToday.weekHint")}>
            <span className="text-[11px] text-text-muted">{t("home.usageToday.week")}</span>
            <svg
              width="100"
              height="22"
              viewBox="0 0 100 22"
              aria-label={t("home.usageToday.weekAria")}
            >
              <path
                d={spark(weekCosts, 100, 22)}
                stroke="#6c57ff"
                strokeWidth="1.5"
                strokeLinecap="round"
                strokeLinejoin="round"
                fill="none"
              />
              {weekEnd ? <circle cx={weekEnd.x} cy={weekEnd.y} r="2.5" fill="#6c57ff" /> : null}
            </svg>
          </div>
          <Link
            to="/usage"
            className="inline-flex h-6 items-center gap-1 rounded-md px-2 text-xs font-medium text-accent-brand-bright"
          >
            {t("home.usageToday.see")}
          </Link>
        </div>
      }
      data-testid="home-usage-today"
    >
      <HomeFrame className="px-5 pt-4 pb-2">
        {usageTodayIsEmpty(today) ? (
          <UsagePeriodEmpty testId="home-usage-today-empty" />
        ) : (
          <>
            <div className="grid grid-cols-2 pb-3">
              <div className="border-r border-border-hairline pr-6">
                <p className="mb-1 text-xs text-text-muted">
                  {t("home.usageToday.cost")} <span>· {t("home.usageToday.estimate")}</span>
                </p>
                <span className="text-3xl leading-9 font-bold tracking-tight tabular-nums">
                  {formats.usd(today.total.costUsd)}
                </span>
              </div>
              <div className="pl-6">
                <p className="mb-1 text-xs text-text-muted">{t("home.usageToday.tokens")}</p>
                <span className="text-3xl leading-9 font-bold tracking-tight tabular-nums">
                  {formats.shortCount(tokensOf(today.total))}
                </span>
              </div>
            </div>
            <div className="border-t border-border-hairline pt-3 pb-2.5">
              <div className="mb-1 flex items-center justify-between">
                <span className="text-xs text-text-muted">{t("home.usageToday.cumulative")}</span>
                <fieldset
                  aria-label={t("home.usageToday.metric")}
                  className="m-0 inline-flex h-7 items-center gap-0.5 rounded-lg border-0 bg-surface-docked p-[3px]"
                >
                  {(["cost", "tokens"] as const).map((own) => (
                    <button
                      key={own}
                      type="button"
                      aria-pressed={metric === own}
                      className={cn(
                        "rounded-md px-2 py-0.5 text-[11px]",
                        metric === own
                          ? "bg-surface-elevated font-semibold text-text-primary"
                          : "text-text-muted",
                      )}
                      onClick={() => setMetric(own)}
                    >
                      {t(`usage.view.${own}`)}
                    </button>
                  ))}
                </fieldset>
              </div>
              <svg
                width="100%"
                height={HEIGHT}
                viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
                className="block max-w-full overflow-visible"
                role="img"
                aria-label={t("home.usageToday.chartAria")}
              >
                {lastX < RIGHT ? (
                  <rect
                    x={lastX}
                    y={TOP}
                    width={RIGHT - lastX}
                    height={BASE - TOP}
                    fill="#f7f8fc"
                  />
                ) : null}
                <line x1={LEFT} x2={RIGHT} y1={BASE} y2={BASE} stroke="#d8dde9" />
                <text x="36" y={BASE + 3.5} textAnchor="end" fill="#57637a" fontSize="11">
                  {axis(0)}
                </text>
                <line
                  x1={LEFT}
                  x2={RIGHT}
                  y1={(BASE + TOP) / 2}
                  y2={(BASE + TOP) / 2}
                  stroke="#e4e8f2"
                  strokeDasharray="3 4"
                />
                <text
                  x="36"
                  y={(BASE + TOP) / 2 + 3.5}
                  textAnchor="end"
                  fill="#57637a"
                  fontSize="11"
                >
                  {axis(mid)}
                </text>
                <line
                  x1={LEFT}
                  x2={RIGHT}
                  y1={TOP}
                  y2={TOP}
                  stroke="#e4e8f2"
                  strokeDasharray="3 4"
                />
                <text x="36" y={TOP + 3.5} textAnchor="end" fill="#57637a" fontSize="11">
                  {axis(ceiling)}
                </text>
                {series.map((own) => {
                  const line = monotonePath(
                    own.points.map((value, index) => {
                      const hour = index === own.points.length - 1 ? nowHour : index;
                      return { x: xOfHour(hour), y: yOf(value, ceiling) };
                    }),
                  );
                  const area =
                    own.points.length === 0
                      ? ""
                      : `${line} L${lastX.toFixed(2)},${BASE} L${LEFT},${BASE} Z`;
                  const last = own.points[own.points.length - 1] ?? 0;
                  return (
                    <g key={own.id}>
                      <path d={area} fill={cliColor(own.id)} fillOpacity="0.12" />
                      <path
                        d={line}
                        fill="none"
                        stroke={cliColor(own.id)}
                        strokeWidth="2"
                        strokeLinejoin="round"
                        strokeLinecap="round"
                      />
                      {own.points.length > 0 ? (
                        <circle
                          cx={lastX}
                          cy={yOf(last, ceiling)}
                          r="4.5"
                          fill={cliColor(own.id)}
                          stroke="#ffffff"
                          strokeWidth="2"
                        />
                      ) : null}
                    </g>
                  );
                })}
                <line
                  x1={lastX}
                  x2={lastX}
                  y1={TOP}
                  y2={BASE}
                  stroke="#94a3b8"
                  strokeDasharray="2 3"
                />
                <text
                  x={lastX}
                  y="10"
                  textAnchor="middle"
                  fill="#334155"
                  fontSize="11"
                  fontWeight="600"
                >
                  {t("home.usageToday.now")}
                </text>
                {hourMarks.map((hour) => (
                  <text
                    key={hour}
                    x={xOfHour(hour)}
                    y="124"
                    textAnchor="middle"
                    fill="#57637a"
                    fontSize="11"
                  >
                    {hour === 0
                      ? t("home.usageToday.midnight")
                      : t("home.usageToday.hour", { hour: String(hour).padStart(2, "0") })}
                  </text>
                ))}
              </svg>
            </div>
            <div className="border-t border-border-hairline pt-2">
              <div className="grid grid-cols-[190px_minmax(0,1fr)_110px_130px] items-center gap-4 text-[11px] leading-4 text-text-muted">
                <span>{t("home.usageToday.agent")}</span>
                <span>{t("home.usageToday.share")}</span>
                <span className="text-right">{t("usage.view.cost")}</span>
                <span className="text-right">{t("usage.view.tokens")}</span>
              </div>
              {(today.providers.length > 0
                ? [...today.providers].sort(
                    (left, right) => right.amount.costUsd - left.amount.costUsd,
                  )
                : byProvider(today.buckets, "cost")
              ).map((agent) => {
                const share = totalCost > 0 ? agent.amount.costUsd / totalCost : 0;
                return (
                  <div
                    key={agent.id}
                    className="grid h-9 grid-cols-[190px_minmax(0,1fr)_110px_130px] items-center gap-4"
                  >
                    <div className="flex min-w-0 items-center gap-2.5">
                      <CliLogo slug={agent.id} className="size-6" />
                      <span className="truncate text-[13px] font-medium">{cliName(agent.id)}</span>
                    </div>
                    <div className="h-1.5 overflow-hidden rounded-full bg-surface-docked">
                      <div
                        className="h-full rounded-full"
                        style={{ width: `${share * 100}%`, background: cliColor(agent.id) }}
                      />
                    </div>
                    <span className="text-right text-[13px] font-semibold tabular-nums">
                      {formats.usd(agent.amount.costUsd)}
                    </span>
                    <span className="text-right text-[13px] text-text-secondary tabular-nums">
                      {t("home.usageToday.tokenCount", {
                        count: formats.shortCount(tokensOf(agent.amount)),
                      })}
                    </span>
                  </div>
                );
              })}
            </div>
          </>
        )}
      </HomeFrame>
    </HomeZone>
  );
}
