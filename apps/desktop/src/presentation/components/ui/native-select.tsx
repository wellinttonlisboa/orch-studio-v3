import type { ComponentProps } from "react";
import { fieldControlClass } from "@/presentation/components/ui/input";
import { cn } from "@/presentation/lib/cn";

/** Native `<select>` styled for simple lists (e.g. project switcher). */
function NativeSelect({
  className,
  controlSize = "default",
  ...props
}: ComponentProps<"select"> & { controlSize?: "sm" | "default" }) {
  return (
    <select
      data-slot="native-select"
      className={cn(
        fieldControlClass,
        "appearance-none bg-[length:1rem] bg-position-[right_0.4rem_center] bg-no-repeat pr-8",
        controlSize === "sm" ? "h-8 text-xs" : "h-9",
        className,
      )}
      {...props}
    />
  );
}

export { NativeSelect };
