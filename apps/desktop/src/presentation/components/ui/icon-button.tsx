import type { ComponentProps } from "react";
import type { AnimatedIconName } from "@/presentation/components/ui/animated-icon";
import { Button } from "@/presentation/components/ui/button";

type IconButtonProps = Omit<ComponentProps<typeof Button>, "children" | "animatedIcon"> & {
  icon: AnimatedIconName;
  label: string;
  size?: "default" | "sm";
  variant?: "ghost" | "outline" | "secondary";
};

export function IconButton({
  icon,
  label,
  size = "default",
  variant = "ghost",
  ...props
}: IconButtonProps) {
  const btnSize = size === "sm" ? "icon-sm" : "icon";
  return (
    <Button animatedIcon={icon} size={btnSize} variant={variant} aria-label={label} {...props} />
  );
}
