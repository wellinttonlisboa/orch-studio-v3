import type { ComponentProps } from "react";
import { cn } from "@/presentation/lib/cn";

function Table({ className, ...props }: ComponentProps<"table">) {
  return (
    <div data-slot="table" className="w-full overflow-x-auto">
      <table className={cn("w-full text-[13px]", className)} {...props} />
    </div>
  );
}

function TableHead({ className, ...props }: ComponentProps<"th">) {
  return (
    <th
      scope="col"
      className={cn(
        "border-b border-border-hairline pb-2 text-left text-xs font-normal text-text-muted not-first:pl-4",
        className,
      )}
      {...props}
    />
  );
}

function TableCell({ className, ...props }: ComponentProps<"td">) {
  return (
    <td
      className={cn("border-b border-border-hairline py-2 not-first:pl-4", className)}
      {...props}
    />
  );
}

/** Classes of a column of numbers. */
const NUMBERS = "text-right whitespace-nowrap tabular-nums";

export { NUMBERS, Table, TableCell, TableHead };
