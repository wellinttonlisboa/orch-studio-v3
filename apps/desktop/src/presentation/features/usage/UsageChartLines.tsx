import { smoothLine } from "@/domain/usage/smoothLine";
import { measureOf, type UsageBucket, type UsageMetric } from "@/domain/usage/usageReport";
import { cliColor } from "@/presentation/features/usage/cliColor";

type UsageChartLinesProps = {
  buckets: UsageBucket[];
  clis: string[];
  metric: UsageMetric;
  /** Value at the top of the chart. */
  top: number;
  looked: number | null;
};

/** A line for each CLI. The points are in the middle of each day or hour. */
export function UsageChartLines({ buckets, clis, metric, top, looked }: UsageChartLinesProps) {
  const lines = clis.map((slug) => ({
    slug,
    points: buckets.map(({ providers }, place) => {
      const own = providers.find(({ id }) => id === slug);
      const value = own ? measureOf(own.amount, metric) : 0;
      return { x: ((place + 0.5) / buckets.length) * 100, y: 100 - (value / top) * 100 };
    }),
  }));
  return (
    <div className="pointer-events-none absolute inset-x-0 top-0 bottom-6" aria-hidden>
      <svg
        className="size-full overflow-visible"
        viewBox="0 0 100 100"
        preserveAspectRatio="none"
        aria-hidden="true"
      >
        {lines.map(({ slug, points }) => (
          <path
            key={slug}
            d={`${smoothLine(points)}V100H${points[0]?.x ?? 0}Z`}
            fill={cliColor(slug)}
            fillOpacity={0.1}
          />
        ))}
        {lines.map(({ slug, points }) => (
          <path
            key={slug}
            data-cli={slug}
            d={smoothLine(points)}
            fill="none"
            stroke={cliColor(slug)}
            strokeWidth={2}
            strokeLinejoin="round"
            strokeLinecap="round"
            vectorEffect="non-scaling-stroke"
          />
        ))}
      </svg>
      {lines.map(({ slug, points }) => {
        const own = looked === null ? undefined : points[looked];
        return own ? (
          <span
            key={slug}
            className="absolute size-2.5 -translate-1/2 rounded-full border-2 border-surface-canvas"
            style={{ left: `${own.x}%`, top: `${own.y}%`, background: cliColor(slug) }}
          />
        ) : null;
      })}
    </div>
  );
}
