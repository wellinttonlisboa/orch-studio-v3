import { measureOf, type UsageBucket, type UsageMetric } from "@/domain/usage/usageReport";
import { cliColor } from "@/presentation/features/usage/cliColor";
import { cn } from "@/presentation/lib/cn";

type UsageChartColumnProps = {
  bucket: UsageBucket;
  /** From the bottom to the top. */
  clis: string[];
  metric: UsageMetric;
  /** Value at the top of the chart. */
  top: number;
  name: string | null;
  looked: boolean;
  onLook: () => void;
};

/** A day or an hour. The whole height answers to the pointer, not only what is painted. */
export function UsageChartColumn(props: UsageChartColumnProps) {
  const { bucket, clis, metric, top, name, looked, onLook } = props;
  const parts = clis.flatMap((slug) => {
    const own = bucket.providers.find(({ id }) => id === slug);
    const value = own ? measureOf(own.amount, metric) : 0;
    return value > 0 ? [{ slug, value }] : [];
  });
  return (
    <div
      className={cn(
        "group/column relative flex min-w-0 flex-1 flex-col items-center",
        looked && "bg-text-primary/4",
      )}
      onPointerEnter={onLook}
    >
      <div className="flex w-3/4 max-w-7 flex-1 flex-col-reverse gap-0.5">
        {parts.map(({ slug, value }, place) => (
          <div
            key={slug}
            data-cli={slug}
            className={cn("min-h-px", place === parts.length - 1 && "rounded-t-[4px]")}
            style={{ height: `${(value / top) * 100}%`, background: cliColor(slug) }}
          />
        ))}
      </div>
      <span className="h-6 w-0 pt-2">
        <span className="flex justify-center group-last/column:justify-end leading-4 whitespace-nowrap">
          {name}
        </span>
      </span>
    </div>
  );
}
