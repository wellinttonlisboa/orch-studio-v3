import type { TFunction } from "i18next";
import type { InitiativeNote } from "@/domain/initiative/initiativeNote";
import type { Project } from "@/domain/project/project";

function nameOf(projects: Project[], id: string): string {
  return projects.find((own) => own.id === id)?.displayName ?? id;
}

/** Live-log line for a recorded initiative fact. */
export function initiativeNoteText(
  t: TFunction,
  note: InitiativeNote,
  projects: Project[],
): string {
  if (note.code === "initiative.activity.started" || note.code === "initiative.activity.done") {
    return t(note.code, { project: nameOf(projects, note.subject) });
  }
  if (note.code === "initiative.activity.mounted") {
    const [project = "", producer = ""] = note.subject.split("|");
    return t(note.code, {
      project: nameOf(projects, project),
      producer: nameOf(projects, producer),
    });
  }
  if (note.code === "initiative.activity.draftLinked") {
    const [project = "", pull = ""] = note.subject.split("|");
    return t(note.code, { project: nameOf(projects, project), pull });
  }
  return t(note.code);
}
