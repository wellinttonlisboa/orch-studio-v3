/** Whose folder a terminal opens in. */
export type TerminalPlace =
  | { type: "home" }
  | { type: "project"; projectId: string }
  | { type: "card"; projectId: string; cardId: string }
  | { type: "conversation"; projectId: string; sessionId: string };

/** A terminal of the computer, and what happens in it. */
export interface Terminal {
  id: string;
  place: TerminalPlace;
  folder: string;
  shell: string;
  /** The action of the project that it was opened for. */
  action: { id: string; name: string } | null;
  /** The program that works in it. */
  program: string | null;
  ended: boolean;
  exitCode: number | null;
}

/** The ones to show with a project open: its own, and the ones of no project. */
export function terminalsOf(terminals: Terminal[], projectId: string | null): Terminal[] {
  return terminals.filter(({ place }) => place.type === "home" || place.projectId === projectId);
}

export function terminalTitle({ action, program, shell }: Terminal): string {
  return action?.name ?? program ?? shell;
}

/** Last part of the folder. */
export function terminalFolder({ place, folder }: Terminal): string {
  return place.type === "home" ? "~" : (folder.split(/[\\/]/).findLast(Boolean) ?? folder);
}
