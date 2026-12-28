import { cn } from "@/presentation/lib/cn";

/** One look for everything in the menu, whether it opens a screen or does something. */
export function sideNavItemClass(collapsed: boolean, className?: string): string {
  return cn(
    "group relative flex min-h-8 items-center gap-2.5 rounded-[10px] px-2.5 py-1 text-[13px] text-text-secondary transition-colors duration-motion-fast hover:text-text-primary",
    collapsed && "mx-auto size-[38px] justify-center rounded-[11px] p-0",
    className,
  );
}
