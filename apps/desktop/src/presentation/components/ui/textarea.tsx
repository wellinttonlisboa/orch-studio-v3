import type { ComponentProps } from "react";
import { fieldControlClass } from "@/presentation/components/ui/input";
import { cn } from "@/presentation/lib/cn";

function Textarea({ className, ...props }: ComponentProps<"textarea">) {
  return (
    <textarea className={cn(fieldControlClass, "min-h-20 resize-y py-2", className)} {...props} />
  );
}

export { Textarea };
