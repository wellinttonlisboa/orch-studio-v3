import type { ReactNode } from "react";
import { cn } from "@/presentation/lib/cn";

type HomeZoneProps = {
  title: string;
  /** How many things wait or work. Nothing is said of zero. */
  count?: number;
  aside?: ReactNode;
  children: ReactNode;
  "data-testid"?: string;
};

/** A part of the first screen, with its name. */
export function HomeZone({ title, count, aside, children, ...props }: HomeZoneProps) {
  return (
    <section className="min-w-0 space-y-2.5" {...props}>
      <header className="flex min-h-6 items-center gap-2">
        <h2 className="text-sm font-semibold">{title}</h2>
        {count ? (
          <span className="text-xs font-semibold text-status-blue tabular-nums">{count}</span>
        ) : null}
        <span className="ml-auto">{aside}</span>
      </header>
      {children}
    </section>
  );
}

/** The frame of what is inside a zone. */
export function HomeFrame({ className, children }: { className?: string; children: ReactNode }) {
  return (
    <div
      className={cn(
        "overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated/70",
        className,
      )}
    >
      {children}
    </div>
  );
}
