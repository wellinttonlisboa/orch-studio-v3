import type { ReactNode } from "react";

type ReviewBoxProps = {
  title: string;
  aside?: ReactNode;
  children: ReactNode;
  "data-testid"?: string;
};

/** A part of the review, with its name and a short fact. */
export function ReviewBox({ title, aside, children, ...props }: ReviewBoxProps) {
  return (
    <section
      className="overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated"
      data-testid={props["data-testid"]}
    >
      <h3 className="flex items-center gap-2 px-3.5 py-2.5 text-[13px] font-semibold">
        <span className="flex-1">{title}</span>
        {aside ? (
          <span className="text-[12.5px] font-medium text-text-muted tabular-nums">{aside}</span>
        ) : null}
      </h3>
      {children}
    </section>
  );
}
