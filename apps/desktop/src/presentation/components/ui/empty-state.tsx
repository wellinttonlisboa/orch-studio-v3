import type { ReactNode } from "react";
import { Card, CardDescription, CardHeader, CardTitle } from "@/presentation/components/ui/card";
import { cn } from "@/presentation/lib/cn";

type EmptyStateProps = {
  title: string;
  description?: string;
  action?: ReactNode;
  className?: string;
};

export function EmptyState({ title, description, action, className }: EmptyStateProps) {
  return (
    <Card variant="outline" padding="lg" className={cn("text-center", className)}>
      <CardHeader className="items-center">
        <CardTitle className="text-base">{title}</CardTitle>
        {description ? <CardDescription>{description}</CardDescription> : null}
      </CardHeader>
      {action ? <div className="flex justify-center pt-1">{action}</div> : null}
    </Card>
  );
}
