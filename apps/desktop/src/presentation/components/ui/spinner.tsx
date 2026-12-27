import { LoaderCircle } from "lucide-react";
import { cn } from "@/presentation/lib/cn";

/** Something is happening. What it is goes in the text beside it. */
function Spinner({ className }: { className?: string }) {
  return (
    <LoaderCircle
      data-slot="spinner"
      aria-hidden
      className={cn("size-3.5 animate-spin text-status-blue motion-reduce:animate-none", className)}
    />
  );
}

export { Spinner };
