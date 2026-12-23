import type { ReactNode } from "react";
import { CardDescription, CardHeader, CardTitle } from "@/presentation/components/ui/card";
import { SurfaceCard } from "@/presentation/components/ui/surface-card";
import { cn } from "@/presentation/lib/cn";

type EmptyStateProps = {
  title: string;
  description?: string;
  action?: ReactNode;
  className?: string;
};

/** Empty placeholder composed from shadcn-derived `SurfaceCard`. */
export function EmptyState({ title, description, action, className }: EmptyStateProps) {
  return (
    <SurfaceCard
      data-slot="empty-state"
      variant="outline"
      padding="lg"
      className={cn("text-center", className)}
    >
      <CardHeader className="items-center">
        <CardTitle className="text-base">{title}</CardTitle>
        {description ? <CardDescription>{description}</CardDescription> : null}
      </CardHeader>
      {action ? <div className="flex justify-center pt-1">{action}</div> : null}
    </SurfaceCard>
  );
}
