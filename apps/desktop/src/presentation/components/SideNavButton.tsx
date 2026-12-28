import type { LucideIcon } from "lucide-react";
import type { ComponentProps } from "react";
import { SideNavIcon } from "@/presentation/components/SideNavIcon";
import { sideNavItemClass } from "@/presentation/components/sideNavItemClass";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/presentation/components/ui/tooltip";

type SideNavButtonProps = Omit<ComponentProps<"button">, "children"> & {
  icon: LucideIcon;
  label: string;
  collapsed: boolean;
};

/** An item of the menu that does something instead of opening a screen. */
export function SideNavButton({ icon, label, collapsed, className, ...rest }: SideNavButtonProps) {
  const button = (
    <button
      type="button"
      className={sideNavItemClass(
        collapsed,
        collapsed ? className : `w-full text-left ${className ?? ""}`,
      )}
      aria-label={collapsed ? label : undefined}
      {...rest}
    >
      <SideNavIcon icon={icon} size={collapsed ? 19 : 16} />
      {collapsed ? null : <span className="truncate">{label}</span>}
    </button>
  );
  if (!collapsed) {
    return button;
  }
  return (
    <Tooltip>
      <TooltipTrigger asChild>{button}</TooltipTrigger>
      <TooltipContent side="right">{label}</TooltipContent>
    </Tooltip>
  );
}
