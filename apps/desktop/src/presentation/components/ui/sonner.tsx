import { Toaster as Sonner, type ToasterProps } from "sonner";
import { cn } from "@/presentation/lib/cn";

export function Toaster({ className, ...props }: ToasterProps) {
  return (
    <Sonner
      theme="dark"
      className={cn("toaster group", className)}
      toastOptions={{
        classNames: {
          toast:
            "group toast group-[.toaster]:bg-surface-elevated group-[.toaster]:text-text-primary group-[.toaster]:border-border-hairline group-[.toaster]:shadow-none",
          description: "group-[.toast]:text-text-secondary",
          actionButton: "group-[.toast]:bg-surface-interactive group-[.toast]:text-text-primary",
          cancelButton: "group-[.toast]:bg-surface-interactive group-[.toast]:text-text-muted",
        },
      }}
      {...props}
    />
  );
}
