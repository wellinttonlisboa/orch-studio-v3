import { cn } from "@/presentation/lib/cn";

type MeterProps = {
  /** From 0 to 100. */
  percent: number;
  /** A place to compare with, from 0 to 100. */
  mark?: number;
  tone?: "normal" | "attention";
  /** Without one it only repeats what is written beside it. */
  label?: string;
  className?: string;
};

/** How much of something there is. */
function Meter({ percent, mark, tone = "normal", label, className }: MeterProps) {
  const size = Math.min(100, Math.max(0, percent));
  const spoken = label
    ? ({
        role: "meter",
        "aria-label": label,
        "aria-valuemin": 0,
        "aria-valuemax": 100,
        "aria-valuenow": Math.round(size),
      } as const)
    : { "aria-hidden": true };
  return (
    <div
      data-slot="meter"
      className={cn("relative h-2 rounded-full bg-surface-interactive", className)}
      {...spoken}
    >
      <div
        className={cn(
          "h-full rounded-full",
          tone === "attention" ? "bg-status-amber" : "bg-accent-brand",
        )}
        style={{ width: `${size}%` }}
      />
      {mark === undefined ? null : (
        <span
          data-slot="meter-mark"
          className="absolute -inset-y-[3px] w-0.5 -translate-x-1/2 rounded-full bg-text-primary"
          style={{ left: `${Math.min(100, Math.max(0, mark))}%` }}
        />
      )}
    </div>
  );
}

export { Meter };
