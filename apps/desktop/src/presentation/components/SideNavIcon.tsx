import type { LucideIcon } from "lucide-react";
import type { ComponentProps } from "react";
import { cn } from "@/presentation/lib/cn";

type SideNavIconProps = ComponentProps<"span"> & {
  icon: LucideIcon;
  size?: number;
};

/** Fixed-size sidebar glyph (lucide-react). */
export function SideNavIcon({ icon: Icon, size = 16, className, ...rest }: SideNavIconProps) {
  return (
    <span className={cn("relative z-10 inline-flex shrink-0", className)} {...rest}>
      <Icon size={size} aria-hidden />
    </span>
  );
}
