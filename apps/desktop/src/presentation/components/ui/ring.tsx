import { cn } from "@/presentation/lib/cn";

const RADIUS = 6.5;
const LENGTH = 2 * Math.PI * RADIUS;

type RingProps = {
  /** From 0 to 1. */
  filled: number;
  tone?: "normal" | "attention";
  className?: string;
};

/** How full something is, small enough for a button. What it means is written beside it. */
function Ring({ filled, tone = "normal", className }: RingProps) {
  const own = Math.min(1, Math.max(0, filled)) * LENGTH;
  return (
    <svg
      data-slot="ring"
      viewBox="0 0 16 16"
      fill="none"
      strokeWidth={2.5}
      className={cn("size-4 shrink-0 -rotate-90", className)}
      aria-hidden="true"
    >
      <circle cx={8} cy={8} r={RADIUS} className="stroke-border-subtle" />
      <circle
        cx={8}
        cy={8}
        r={RADIUS}
        strokeDasharray={`${own} ${LENGTH}`}
        className={tone === "attention" ? "stroke-status-amber" : "stroke-accent-brand"}
      />
    </svg>
  );
}

export { Ring };
