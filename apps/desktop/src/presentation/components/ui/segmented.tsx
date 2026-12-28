import type { LucideIcon } from "lucide-react";
import { cn } from "@/presentation/lib/cn";

type SegmentedProps<Value extends string> = {
  /** What is being picked, for who does not see it. */
  label: string;
  /** With an icon the label is only told to who points at it. */
  options: readonly { value: Value; label: string; icon?: LucideIcon }[];
  value: Value;
  onChange: (value: Value) => void;
  className?: string;
  "data-testid"?: string;
};

/** One of a few, all in sight. */
function Segmented<Value extends string>({
  label,
  options,
  value,
  onChange,
  className,
  "data-testid": testId,
}: SegmentedProps<Value>) {
  return (
    <fieldset
      data-slot="segmented"
      data-testid={testId}
      className={cn(
        "inline-flex h-8 rounded-md border border-border-hairline bg-surface-docked p-0.5",
        className,
      )}
      aria-label={label}
    >
      {options.map(({ icon: Icon, ...own }) => (
        <button
          key={own.value}
          type="button"
          data-testid={testId ? `${testId}-${own.value}` : undefined}
          className={cn(
            "rounded text-xs font-medium transition-colors duration-motion-fast",
            Icon ? "grid w-8 place-items-center" : "px-2.5",
            own.value === value
              ? "bg-surface-interactive text-text-primary"
              : "text-text-secondary hover:text-text-primary",
          )}
          aria-pressed={own.value === value}
          aria-label={Icon ? own.label : undefined}
          title={Icon ? own.label : undefined}
          onClick={() => onChange(own.value)}
        >
          {Icon ? <Icon className="size-4" aria-hidden /> : own.label}
        </button>
      ))}
    </fieldset>
  );
}

export { Segmented };
