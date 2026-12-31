import type { LucideIcon } from "lucide-react";
import type { ButtonHTMLAttributes } from "react";
import { cn } from "@/presentation/lib/cn";

type IconButtonProps = ButtonHTMLAttributes<HTMLButtonElement> & {
  icon: LucideIcon;
  label: string;
  active?: boolean;
  dim?: boolean;
  iconClassName?: string;
};

/** 26–28px ghost icon control used across the shell chrome. */
export function IconButton({
  icon: Icon,
  label,
  active = false,
  dim = false,
  className,
  iconClassName,
  ...props
}: IconButtonProps) {
  return (
    <button
      type="button"
      aria-label={label}
      className={cn(
        "grid size-[26px] place-items-center rounded-md text-text-muted hover:bg-frame-hover",
        active && "bg-frame-active text-text-primary",
        dim && "opacity-40",
        className,
      )}
      {...props}
    >
      <Icon className={cn("size-3.5", iconClassName)} strokeWidth={1.75} aria-hidden />
    </button>
  );
}
