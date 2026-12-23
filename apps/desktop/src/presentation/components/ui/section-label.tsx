import type { ComponentProps } from "react";
import { Label } from "@/presentation/components/ui/label";
import { cn } from "@/presentation/lib/cn";

type SectionLabelProps = ComponentProps<typeof Label>;

/** Secondary section label derived from shadcn/ui `Label`. */
export function SectionLabel({ className, ...props }: SectionLabelProps) {
  return (
    <Label
      data-slot="section-label"
      className={cn("text-xs font-medium text-muted-foreground", className)}
      {...props}
    />
  );
}
