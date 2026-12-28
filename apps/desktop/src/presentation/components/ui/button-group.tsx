import type { ComponentProps } from "react";
import { cn } from "@/presentation/lib/cn";

/** Buttons joined in one: the first does the usual, and the last opens the other ways. */
function ButtonGroup({ className, ...props }: ComponentProps<"div">) {
  return (
    // biome-ignore lint/a11y/useSemanticElements: a fieldset is for fields
    <div
      role="group"
      data-slot="button-group"
      className={cn(
        "inline-flex [&>*:not(:first-child)]:rounded-l-none [&>*:not(:first-child)]:border-l [&>*:not(:first-child)]:border-l-border-hairline [&>*:not(:last-child)]:rounded-r-none [&>*:not(:last-child)]:border-r-0",
        "[&>[data-variant=default]:not(:first-child)]:border-l-primary-foreground/25",
        className,
      )}
      {...props}
    />
  );
}

export { ButtonGroup };
