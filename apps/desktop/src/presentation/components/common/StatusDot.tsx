import { cn } from "@/presentation/lib/cn";

export type StatusDotTone = "green" | "amber" | "accent" | "muted";

const TONE: Record<StatusDotTone, string> = {
  green: "bg-status-emerald",
  amber: "bg-status-amber",
  accent: "bg-accent-brand",
  muted: "bg-text-faint",
};

type StatusDotProps = {
  tone: StatusDotTone;
  className?: string;
};

/** 6px status mark shared by the tree, lists, board, and status bar. */
export function StatusDot({ tone, className }: StatusDotProps) {
  return (
    <span className={cn("size-1.5 shrink-0 rounded-full", TONE[tone], className)} aria-hidden />
  );
}
