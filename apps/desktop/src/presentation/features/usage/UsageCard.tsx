import type { ReactNode } from "react";
import { Card } from "@/presentation/components/ui/card";
import { cn } from "@/presentation/lib/cn";

type UsageCardProps = {
  /** None when what is around already says it. */
  title?: ReactNode;
  aside?: ReactNode;
  className?: string;
  /** Without a frame, on the page itself. */
  bare?: boolean;
  children: ReactNode;
  "data-testid"?: string;
};

/** A part of the numbers, with its name. */
export function UsageCard({ title, aside, className, bare, children, ...props }: UsageCardProps) {
  return (
    <Card
      className={cn(
        "gap-3 border-border-hairline p-4 shadow-none",
        bare && "border-0 bg-transparent p-0",
        className,
      )}
      {...props}
    >
      {title ? (
        <header className="flex min-h-6 flex-wrap items-center justify-between gap-x-4 gap-y-1">
          <h3 className="text-sm font-semibold">{title}</h3>
          {aside}
        </header>
      ) : null}
      {children}
    </Card>
  );
}
