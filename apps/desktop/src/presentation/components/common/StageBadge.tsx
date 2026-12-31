import { cn } from "@/presentation/lib/cn";

type StageBadgeProps = {
  label: string;
  accent?: boolean;
  className?: string;
};

/** Compact stage chip used on cards, lists, and the card panel header. */
export function StageBadge({ label, accent = false, className }: StageBadgeProps) {
  return (
    <span
      className={cn(
        "inline-flex items-center rounded-[5px] px-1.5 py-0.5 text-[11px] font-medium",
        accent ? "bg-accent-muted text-accent-brand" : "bg-surface-docked text-text-secondary",
        className,
      )}
    >
      {label}
    </span>
  );
}
