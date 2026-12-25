import { useEffect, useState } from "react";
import { Toaster as Sonner, type ToasterProps } from "sonner";
import { cn } from "@/presentation/lib/cn";
import { resolveTheme, useUiStore } from "@/stores/uiStore";

export function Toaster({ className, ...props }: ToasterProps) {
  const themePreference = useUiStore((s) => s.themePreference);
  const [prefersDark, setPrefersDark] = useState(
    () => window.matchMedia("(prefers-color-scheme: dark)").matches,
  );

  useEffect(() => {
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const listener = () => setPrefersDark(media.matches);
    media.addEventListener("change", listener);
    return () => media.removeEventListener("change", listener);
  }, []);

  const sonnerTheme = resolveTheme(themePreference, prefersDark) === "dark" ? "dark" : "light";

  return (
    <Sonner
      theme={sonnerTheme}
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
