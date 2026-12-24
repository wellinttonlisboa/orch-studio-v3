import type { ReactNode } from "react";
import { Separator } from "@/presentation/components/ui/separator";
import { cn } from "@/presentation/lib/cn";

type PanelHeaderProps = {
  title: ReactNode;
  description?: ReactNode;
  actions?: ReactNode;
  className?: string;
  headingTestId?: string;
};

/** Feature panel title row composed from catalog primitives. */
export function PanelHeader({
  title,
  description,
  actions,
  className,
  headingTestId,
}: PanelHeaderProps) {
  return (
    <header data-slot="panel-header" className={cn("space-y-3", className)}>
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="min-w-0 space-y-1">
          <h2
            data-testid={headingTestId}
            className="text-lg font-semibold leading-tight tracking-tight"
          >
            {title}
          </h2>
          {description ? <p className="text-sm text-muted-foreground">{description}</p> : null}
        </div>
        {actions ? <div className="flex shrink-0 items-center gap-2">{actions}</div> : null}
      </div>
      <Separator />
    </header>
  );
}
