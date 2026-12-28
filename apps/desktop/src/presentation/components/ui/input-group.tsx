import type { ComponentProps } from "react";
import { cn } from "@/presentation/lib/cn";

/** A field with something inside of it, such as a button or an icon. Its frame is of the group. */
function InputGroup({ className, ...props }: ComponentProps<"div">) {
  return (
    <div
      data-slot="input-group"
      className={cn(
        "flex h-10 items-center gap-1.5 rounded-lg border border-border-subtle bg-surface-docked pr-1 transition-[border-color,box-shadow]",
        "has-[input:focus-visible]:border-ring has-[input:focus-visible]:ring-[3px] has-[input:focus-visible]:ring-ring/30",
        "has-[input[aria-invalid=true]]:border-destructive",
        className,
      )}
      {...props}
    />
  );
}

function InputGroupInput({ className, ...props }: ComponentProps<"input">) {
  return (
    <input
      data-slot="input-group-input"
      className={cn(
        "h-full min-w-0 flex-1 rounded-lg bg-transparent pl-3 text-sm outline-none placeholder:text-text-muted disabled:text-text-muted",
        className,
      )}
      {...props}
    />
  );
}

export { InputGroup, InputGroupInput };
