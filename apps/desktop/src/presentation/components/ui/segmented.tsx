import { cn } from "@/presentation/lib/cn";

type SegmentedProps<Value extends string> = {
  /** What is being picked, for who does not see it. */
  label: string;
  options: readonly { value: Value; label: string }[];
  value: Value;
  onChange: (value: Value) => void;
  "data-testid"?: string;
};

/** One of a few, all in sight. */
function Segmented<Value extends string>({
  label,
  options,
  value,
  onChange,
  "data-testid": testId,
}: SegmentedProps<Value>) {
  return (
    <fieldset
      data-slot="segmented"
      data-testid={testId}
      className="inline-flex rounded-md border border-border-hairline bg-surface-docked p-0.5"
      aria-label={label}
    >
      {options.map((own) => (
        <button
          key={own.value}
          type="button"
          data-testid={testId ? `${testId}-${own.value}` : undefined}
          className={cn(
            "rounded px-2.5 py-1 text-xs font-medium transition-colors duration-motion-fast",
            own.value === value
              ? "bg-surface-interactive text-text-primary"
              : "text-text-secondary hover:text-text-primary",
          )}
          aria-pressed={own.value === value}
          onClick={() => onChange(own.value)}
        >
          {own.label}
        </button>
      ))}
    </fieldset>
  );
}

export { Segmented };
