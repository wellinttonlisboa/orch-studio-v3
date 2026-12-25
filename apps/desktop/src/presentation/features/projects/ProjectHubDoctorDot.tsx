import type { ProjectHubDoctorLevel } from "@/domain/project/projectHubEntry";
import { cn } from "@/presentation/lib/cn";

type ProjectHubDoctorDotProps = {
  level: ProjectHubDoctorLevel;
  className?: string;
};

/** 6px status dot — the only color accent on hub cards. */
export function ProjectHubDoctorDot({ level, className }: ProjectHubDoctorDotProps) {
  return (
    <span
      className={cn(
        "inline-block size-1.5 shrink-0 rounded-full",
        level === "ok" && "bg-status-emerald",
        level === "warning" && "bg-status-amber",
        level === "error" && "bg-status-rose",
        className,
      )}
      aria-hidden
    />
  );
}
