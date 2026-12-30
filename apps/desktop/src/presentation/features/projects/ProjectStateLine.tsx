import { useTranslation } from "react-i18next";
import { Spinner } from "@/presentation/components/ui/spinner";
import type { ProjectState } from "@/presentation/features/projects/projectState";
import { cn } from "@/presentation/lib/cn";

const TONE: Record<ProjectState["kind"], { text: string; dot: string }> = {
  waiting: { text: "text-status-amber", dot: "bg-status-amber" },
  working: { text: "text-status-blue", dot: "" },
  problems: { text: "text-status-amber", dot: "bg-status-amber" },
  health: { text: "text-status-amber", dot: "bg-status-amber" },
  notPrepared: { text: "text-text-secondary", dot: "bg-text-muted" },
  fine: { text: "text-text-secondary", dot: "bg-status-emerald" },
};

/** What matters most about a project now, in a line. */
export function ProjectStateLine({ state }: { state: ProjectState }) {
  const { t } = useTranslation();
  const tone = TONE[state.kind];
  return (
    <p className={cn("flex items-center gap-2 text-[13px] font-medium", tone.text)}>
      {state.kind === "working" ? (
        <Spinner className="size-3" />
      ) : (
        <span className={cn("size-2 shrink-0 rounded-full", tone.dot)} aria-hidden />
      )}
      {t(`projects.state.${state.kind}`, { count: state.count })}
    </p>
  );
}
