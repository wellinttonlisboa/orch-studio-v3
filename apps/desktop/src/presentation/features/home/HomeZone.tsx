import type { ComponentProps, ReactNode } from "react";
import { cn } from "@/presentation/lib/cn";

type HomeZoneProps = {
  title: string;
  /** How many things wait or work. Nothing is said of zero. */
  count?: number;
  /** Amber for what waits, blue for what runs, docked for a list of projects. */
  countTone?: "blue" | "amber" | "docked";
  aside?: ReactNode;
  children: ReactNode;
  "data-testid"?: string;
};

const COUNT_TONE = {
  blue: "bg-[#dbeafe] text-status-blue",
  amber: "bg-[#fef3c7] text-status-amber",
  docked: "bg-surface-docked text-text-secondary",
} as const;

/** A part of the first screen, with its name. */
export function HomeZone({
  title,
  count,
  countTone = "blue",
  aside,
  children,
  ...props
}: HomeZoneProps) {
  return (
    <section className="min-w-0 space-y-2.5" {...props}>
      <header className="flex min-h-6 items-center gap-2">
        <h2 className="text-sm font-semibold">{title}</h2>
        {count ? (
          <span
            className={`rounded-full px-2 py-0.5 text-[11px] font-semibold tabular-nums ${COUNT_TONE[countTone]}`}
          >
            {count}
          </span>
        ) : null}
        <span className="ml-auto">{aside}</span>
      </header>
      {children}
    </section>
  );
}

/** The frame of what is inside a zone. */
export function HomeFrame({ className, ...props }: ComponentProps<"div">) {
  return (
    <div
      className={cn(
        "overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated/70",
        className,
      )}
      {...props}
    />
  );
}
