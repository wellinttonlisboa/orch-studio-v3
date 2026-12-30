import { useTranslation } from "react-i18next";
import type { ActivityPulse } from "@/application/ports/agentRunGateway";
import type { Initiative } from "@/domain/initiative/initiative";
import type { Project } from "@/domain/project/project";
import { iconOf } from "@/domain/project/projectIcon";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { initiativeNoteText } from "@/presentation/features/initiative/initiativeNoteText";
import { useFormats } from "@/presentation/hooks/useFormats";

type InitiativeLiveActivityProps = {
  initiative: Initiative;
  projects: Project[];
  events: ActivityPulse[];
};

function stampOf(atUnixMs: number, events: ActivityPulse[]): number {
  const match = events.find(
    (own) =>
      Math.abs(own.atUnixMs - atUnixMs) < 2_000 &&
      (own.kind === "initiative_changed" ||
        own.kind === "run_started" ||
        own.kind === "run_finished"),
  );
  return match?.atUnixMs ?? atUnixMs;
}

/** Live log of an initiative, timestamped from the activity bus when a matching event exists. */
export function InitiativeLiveActivity({
  initiative,
  projects,
  events,
}: InitiativeLiveActivityProps) {
  const { t } = useTranslation();
  const { clock } = useFormats();
  const live =
    initiative.children.find((own) => own.status === "implementing" || own.status === "testing") ??
    initiative.children.find((own) => own.status === "done") ??
    initiative.children[0];
  const project = projects.find((own) => own.id === live?.projectId);
  const notes = initiative.notes.slice(-5);
  return (
    <section className="rounded-xl border border-border-hairline bg-surface-elevated px-4 py-2">
      <div className="mb-2 flex items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <p className="text-sm font-semibold">{t("initiative.live")}</p>
          {project ? (
            <span className="inline-flex items-center gap-1.5 rounded-md border border-border-hairline px-1.5 py-0.5 text-[11px] font-medium">
              <ProjectTile
                icon={iconOf(project)}
                size="sm"
                className="size-[16px] rounded-[4px] text-[8px]"
              />
              {project.displayName}
            </span>
          ) : null}
        </div>
        <span className="inline-flex items-center gap-1.5 text-[11px] font-medium text-status-blue">
          <span className="size-1.5 rounded-full bg-status-blue" aria-hidden />
          {t("initiative.liveNow")}
        </span>
      </div>
      <ul className="space-y-1 font-mono text-[12px] text-text-muted">
        {notes.map((note) => (
          <li key={`${note.code}-${note.atUnixMs}-${note.subject}`} className="flex gap-3">
            <span className="shrink-0 tabular-nums">{clock(stampOf(note.atUnixMs, events))}</span>
            <span>{initiativeNoteText(t, note, projects)}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}
