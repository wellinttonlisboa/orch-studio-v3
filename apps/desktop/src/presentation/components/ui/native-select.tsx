import type { ComponentProps } from "react";
import { cn } from "@/presentation/lib/cn";

const nativeSelectClass = cn(
  "h-9 w-full min-w-0 rounded-md border border-input bg-transparent px-3 py-1 text-sm shadow-xs transition-[color,box-shadow] outline-none",
  "focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50",
  "disabled:cursor-not-allowed disabled:opacity-50",
);

/** Native `<select>` aligned with official shadcn/ui field styling. */
function NativeSelect({
  className,
  controlSize = "default",
  ...props
}: ComponentProps<"select"> & { controlSize?: "sm" | "default" }) {
  return (
    <select
      data-slot="native-select"
      className={cn(
        nativeSelectClass,
        "appearance-none bg-[length:1rem] bg-position-[right_0.4rem_center] bg-no-repeat pr-8",
        controlSize === "sm" ? "h-8 text-xs" : "h-9",
        className,
      )}
      {...props}
    />
  );
}

export { NativeSelect, nativeSelectClass };
