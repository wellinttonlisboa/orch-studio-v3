import { cn } from "@/presentation/lib/cn";

type NeedsYouCountBadgeProps = {
  count: number;
  className?: string;
};

/** The accent count that sits on the Inbox icon and on the Needs you header. */
export function NeedsYouCountBadge({ count, className }: NeedsYouCountBadgeProps) {
  return (
    <span
      className={cn(
        "grid h-[16px] min-w-[16px] place-items-center rounded-full bg-accent-brand px-1 text-[10px] font-bold leading-none text-accent-brand-foreground tabular-nums",
        className,
      )}
    >
      {count > 9 ? "9+" : count}
    </span>
  );
}
