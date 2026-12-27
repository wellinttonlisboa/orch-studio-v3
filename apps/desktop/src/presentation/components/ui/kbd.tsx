import type { ComponentProps } from "react";
import { cn } from "@/presentation/lib/cn";

/** Keys to press. */
function Kbd({ className, ...props }: ComponentProps<"kbd">) {
  return (
    <kbd
      data-slot="kbd"
      className={cn("font-sans text-[11px] font-normal text-text-muted", className)}
      {...props}
    />
  );
}

export { Kbd };
