import type { ReactNode } from "react";
import { cn } from "@/presentation/lib/cn";

type ChoiceProps = {
  /** Number or icon in front. */
  mark: ReactNode;
  picked: boolean;
  onPick: () => void;
  /** Whether others may be picked together with it. */
  many?: boolean;
  disabled?: boolean;
  children: ReactNode;
  "data-testid"?: string;
};

/** One answer of a few: the whole box picks it. */
function Choice({ mark, picked, onPick, many = false, children, ...props }: ChoiceProps) {
  return (
    // biome-ignore lint/a11y/useAriaPropsSupportedByRole: both roles have a checked state
    <button
      type="button"
      role={many ? "checkbox" : "radio"}
      aria-checked={picked}
      data-slot="choice"
      className={cn(
        "flex w-full items-center gap-3 rounded-xl border border-border-subtle bg-surface-canvas/40 p-3 text-left text-sm text-text-secondary transition-colors duration-motion-fast hover:border-accent-brand/60 hover:text-text-primary disabled:pointer-events-none disabled:opacity-60",
        picked &&
          "border-accent-brand bg-linear-to-r from-accent-brand/20 to-accent-brand/8 text-text-primary ring-3 ring-accent-brand/15",
      )}
      onClick={onPick}
      {...props}
    >
      <span
        className={cn(
          "grid h-[22px] min-w-[22px] shrink-0 place-items-center rounded-md border border-border-subtle text-xs font-semibold",
          picked && "border-accent-brand",
        )}
      >
        {mark}
      </span>
      <span className="flex min-w-0 flex-1 items-center justify-between gap-3">{children}</span>
    </button>
  );
}

export { Choice };
