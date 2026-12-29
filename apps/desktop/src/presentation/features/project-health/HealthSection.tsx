import { type ReactNode, useId } from "react";

/** A few lines about the same thing, under its name. */
export function HealthSection({ title, children }: { title: string; children: ReactNode }) {
  const id = useId();
  return (
    <section aria-labelledby={id} className="min-w-0 space-y-2">
      <h3 id={id} className="text-[12.5px] font-semibold text-text-secondary">
        {title}
      </h3>
      <ul className="divide-y divide-border-hairline overflow-hidden rounded-xl border border-border-hairline bg-surface-docked/50">
        {children}
      </ul>
    </section>
  );
}
