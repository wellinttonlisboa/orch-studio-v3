import type { ReactNode } from "react";
import { cn } from "@/presentation/lib/cn";

/** What an icon of a panel needs to know: it changes with the panel. */
export type PanelIconProps = { open: boolean };

/** The window every panel icon is drawn in, tinted while the panel is open. */
export function PanelFrame({ open, children }: PanelIconProps & { children: ReactNode }) {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      className="size-[18px]"
      aria-hidden
    >
      <rect
        x="2.5"
        y="4"
        width="19"
        height="16"
        rx="5"
        fill="currentColor"
        className={cn(
          "transition-[fill-opacity]",
          open ? "[fill-opacity:.14]" : "[fill-opacity:0]",
        )}
      />
      {children}
    </svg>
  );
}
