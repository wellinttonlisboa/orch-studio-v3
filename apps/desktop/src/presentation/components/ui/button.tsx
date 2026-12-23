import { useIconHover } from "@animateicons/react";
import { Slot } from "@radix-ui/react-slot";
import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentProps, ReactNode } from "react";
import { AnimatedIcon, type AnimatedIconName } from "@/presentation/components/ui/animated-icon";
import { cn } from "@/presentation/lib/cn";

const buttonVariants = cva(
  "inline-flex shrink-0 items-center justify-center gap-2 whitespace-nowrap rounded-md border text-sm font-medium transition-[color,background,border,box-shadow] duration-[var(--duration-motion-fast)] ease-[var(--ease-motion-standard)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--color-focus-ring)] disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0",
  {
    variants: {
      variant: {
        default:
          "border-transparent bg-[var(--color-accent)] text-[var(--color-accent-foreground)] shadow-sm hover:brightness-110",
        secondary:
          "border-[var(--color-border-hairline)] bg-[var(--color-surface-2)] text-[var(--color-text-primary)] hover:bg-[var(--color-surface-elevated)]",
        outline:
          "border-[var(--color-border-subtle)] bg-transparent text-[var(--color-text-primary)] hover:bg-[var(--color-surface-2)]",
        ghost:
          "border-transparent bg-transparent text-[var(--color-text-secondary)] hover:bg-[var(--color-surface-2)] hover:text-[var(--color-text-primary)]",
        destructive:
          "border-transparent bg-[var(--color-destructive-muted)] text-[var(--color-destructive)] hover:bg-[var(--color-destructive)] hover:text-white",
      },
      size: {
        default: "h-9 px-3.5 py-2",
        sm: "h-8 rounded-md px-2.5 text-xs",
        xs: "h-7 rounded px-2 text-[11px]",
        lg: "h-10 px-4",
        icon: "size-9 p-0",
        "icon-sm": "size-8 p-0",
      },
    },
    defaultVariants: {
      variant: "default",
      size: "default",
    },
  },
);

type ButtonProps = ComponentProps<"button"> &
  VariantProps<typeof buttonVariants> & {
    asChild?: boolean;
    animatedIcon?: AnimatedIconName;
    iconPosition?: "start" | "end";
    children?: ReactNode;
  };

function Button({
  className,
  variant,
  size,
  asChild = false,
  animatedIcon,
  iconPosition = "start",
  children,
  type = "button",
  ...props
}: ButtonProps) {
  const Comp = asChild ? Slot : "button";
  const { ref, triggerProps } = useIconHover();
  const iconSize = size === "xs" || size === "sm" ? 16 : 18;
  const icon = animatedIcon ? (
    <AnimatedIcon ref={animatedIcon ? ref : undefined} name={animatedIcon} size={iconSize} />
  ) : null;

  return (
    <Comp
      type={asChild ? undefined : type}
      className={cn(buttonVariants({ variant, size, className }))}
      {...(animatedIcon ? triggerProps : {})}
      {...props}
    >
      {iconPosition === "start" ? icon : null}
      {children}
      {iconPosition === "end" ? icon : null}
    </Comp>
  );
}

export { Button, buttonVariants };
