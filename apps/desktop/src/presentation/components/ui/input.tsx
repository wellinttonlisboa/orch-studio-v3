import { cva } from "class-variance-authority";
import type { ComponentProps } from "react";
import { cn } from "@/presentation/lib/cn";

export const fieldControlClass = cn(
  "flex w-full min-w-0 rounded-md border border-[var(--color-border-subtle)] bg-[var(--color-surface-1)] px-2.5 py-1.5 text-sm text-[var(--color-text-primary)] shadow-xs transition-[border-color,box-shadow] duration-[var(--duration-motion-fast)] placeholder:text-[var(--color-text-muted)] focus-visible:border-[var(--color-accent)] focus-visible:ring-2 focus-visible:ring-[var(--color-focus-ring)] disabled:cursor-not-allowed disabled:opacity-50",
);

const inputVariants = cva(fieldControlClass, {
  variants: {
    size: {
      default: "h-9",
      sm: "h-8 text-xs",
    },
  },
  defaultVariants: {
    size: "default",
  },
});

type InputProps = Omit<ComponentProps<"input">, "size"> & {
  size?: "default" | "sm";
};

function Input({ className, size = "default", type = "text", ...props }: InputProps) {
  return <input type={type} className={cn(inputVariants({ size }), className)} {...props} />;
}

export { Input, inputVariants };
