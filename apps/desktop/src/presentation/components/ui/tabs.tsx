import * as TabsPrimitive from "@radix-ui/react-tabs";
import { LayoutGroup, motion } from "motion/react";
import type { ComponentProps } from "react";
import { cn } from "@/presentation/lib/cn";

function Tabs({ className, ...props }: ComponentProps<typeof TabsPrimitive.Root>) {
  return (
    <TabsPrimitive.Root
      data-slot="tabs"
      className={cn("flex flex-col gap-3", className)}
      {...props}
    />
  );
}

function TabsList({ className, ...props }: ComponentProps<typeof TabsPrimitive.List>) {
  return (
    <TabsPrimitive.List
      data-slot="tabs-list"
      className={cn(
        "relative inline-flex h-9 items-center gap-1 rounded-lg border border-[var(--color-border-hairline)] bg-[var(--color-surface-2)] p-1",
        className,
      )}
      {...props}
    />
  );
}

function TabsTrigger({ className, ...props }: ComponentProps<typeof TabsPrimitive.Trigger>) {
  return (
    <TabsPrimitive.Trigger
      data-slot="tabs-trigger"
      className={cn(
        "relative inline-flex h-7 items-center justify-center rounded-md px-3 text-xs font-medium text-[var(--color-text-secondary)] transition-colors duration-[var(--duration-motion-fast)] hover:text-[var(--color-text-primary)] data-[state=active]:text-[var(--color-text-primary)] focus-visible:outline-none disabled:pointer-events-none disabled:opacity-50",
        className,
      )}
      {...props}
    />
  );
}

export function TabNavIndicator({ layoutId, active }: { layoutId: string; active: boolean }) {
  if (!active) {
    return null;
  }
  return (
    <motion.span
      layoutId={layoutId}
      className="absolute inset-0 -z-10 rounded-md bg-[var(--color-accent-muted)]"
      transition={{ type: "spring", stiffness: 420, damping: 32 }}
    />
  );
}

function TabsContent({ className, ...props }: ComponentProps<typeof TabsPrimitive.Content>) {
  return (
    <TabsPrimitive.Content
      data-slot="tabs-content"
      className={cn(
        "animate-in fade-in-0 duration-[var(--duration-motion-fast)] focus-visible:outline-none",
        className,
      )}
      {...props}
    />
  );
}

function TabsListMotion({
  layoutId = "tabs-pill",
  children,
  ...props
}: ComponentProps<typeof TabsList> & { layoutId?: string }) {
  return (
    <LayoutGroup id={layoutId}>
      <TabsList {...props}>{children}</TabsList>
    </LayoutGroup>
  );
}

export { Tabs, TabsContent, TabsList, TabsListMotion, TabsTrigger };
