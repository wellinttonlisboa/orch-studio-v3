import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentProps, HTMLAttributes } from "react";
import { cn } from "@/presentation/lib/cn";

const cardVariants = cva(
  "rounded-xl border border-[var(--color-border-hairline)] text-[var(--color-text-primary)] shadow-[0_1px_0_color-mix(in_oklch,white_6%,transparent),0_12px_28px_color-mix(in_oklch,black_10%,transparent)]",
  {
    variants: {
      variant: {
        elevated: "bg-[var(--color-surface-elevated)] backdrop-blur-md",
        surface:
          "bg-[linear-gradient(165deg,color-mix(in_oklch,var(--color-surface-2)_92%,var(--color-accent-muted)),var(--color-surface-1))]",
        outline: "bg-[var(--color-surface-1)]",
        ghost: "border-transparent bg-transparent shadow-none",
      },
      padding: {
        none: "p-0",
        sm: "p-3",
        md: "p-4",
        lg: "p-5",
      },
    },
    defaultVariants: {
      variant: "surface",
      padding: "md",
    },
  },
);

type CardProps = HTMLAttributes<HTMLDivElement> & VariantProps<typeof cardVariants>;

function Card({ className, variant, padding, ...props }: CardProps) {
  return <div className={cn(cardVariants({ variant, padding, className }))} {...props} />;
}

function CardHeader({ className, ...props }: ComponentProps<"div">) {
  return <div className={cn("flex flex-col gap-1.5", className)} {...props} />;
}

function CardTitle({ className, ...props }: ComponentProps<"h3">) {
  return (
    <h3
      className={cn("text-base font-semibold leading-tight tracking-tight", className)}
      {...props}
    />
  );
}

function CardDescription({ className, ...props }: ComponentProps<"p">) {
  return <p className={cn("text-sm text-[var(--color-text-secondary)]", className)} {...props} />;
}

function CardContent({ className, ...props }: ComponentProps<"div">) {
  return <div className={cn("", className)} {...props} />;
}

function CardFooter({ className, ...props }: ComponentProps<"div">) {
  return <div className={cn("flex items-center gap-2", className)} {...props} />;
}

export { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle, cardVariants };
