import type { ReactNode } from "react";
import { cn } from "@/presentation/lib/cn";

type Fact = { label: string; value: ReactNode };

/** Names and values, one pair in each line. */
function Facts({ facts, className }: { facts: Fact[]; className?: string }) {
  return (
    <dl data-slot="facts" className={cn("space-y-1.5 text-[13px]", className)}>
      {facts.map((fact) => (
        <div key={fact.label} className="flex justify-between gap-3">
          <dt className="shrink-0 text-text-secondary">{fact.label}</dt>
          <dd className="min-w-0 truncate text-right text-text-primary tabular-nums">
            {fact.value}
          </dd>
        </div>
      ))}
    </dl>
  );
}

export { type Fact, Facts };
