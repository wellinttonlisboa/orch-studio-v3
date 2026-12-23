import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentProps } from "react";
import { Card } from "@/presentation/components/ui/card";
import { cn } from "@/presentation/lib/cn";

const surfaceCardVariants = cva("", {
  variants: {
    variant: {
      elevated: "border-border/60 bg-card shadow-md backdrop-blur-md",
      surface: "border-border/50 bg-card shadow-sm",
      outline: "border-border bg-card/80 shadow-xs",
      ghost: "border-transparent bg-transparent shadow-none",
    },
    padding: {
      none: "gap-0 py-0 [&>[data-slot=card-header]]:px-0 [&>[data-slot=card-content]]:px-0",
      sm: "gap-4 py-4 [&>[data-slot=card-header]]:px-4 [&>[data-slot=card-content]]:px-4",
      md: "gap-6 py-6",
      lg: "gap-6 py-8 [&>[data-slot=card-header]]:px-8 [&>[data-slot=card-content]]:px-8",
    },
  },
  defaultVariants: {
    variant: "surface",
    padding: "md",
  },
});

type SurfaceCardProps = ComponentProps<typeof Card> & VariantProps<typeof surfaceCardVariants>;

/** Orch layout card derived from official shadcn/ui `Card`. */
function SurfaceCard({ className, variant, padding, ...props }: SurfaceCardProps) {
  return (
    <Card
      data-slot="surface-card"
      className={cn(surfaceCardVariants({ variant, padding }), className)}
      {...props}
    />
  );
}

export { SurfaceCard, surfaceCardVariants };
