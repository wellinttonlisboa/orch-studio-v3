/** Pictures that an action may have. */
export const ACTION_ICONS = ["play", "globe", "flask", "package", "terminal", "bolt"] as const;
export type ActionIcon = (typeof ACTION_ICONS)[number];

/** The team, through the repository, or only the person of this computer. */
export type ActionOwner = "team" | "person";

/** A command with a name, that runs in a terminal of the project. */
export interface ProjectAction {
  id: string;
  owner: ActionOwner;
  name: string;
  command: string;
  icon: ActionIcon;
  /** From 1 to 9. */
  shortcut: number | null;
  /** Its owner has it as the main one. */
  main: boolean;
  /** It prepares each new copy of the project, before an agent works there. */
  onNewCopy: boolean;
  /** False while nobody on this computer let it run. */
  trusted: boolean;
}

/** What a person writes. */
export type ProjectActionDraft = Omit<ProjectAction, "trusted">;

export const SHORTCUT_DIGITS = [1, 2, 3, 4, 5, 6, 7, 8, 9] as const;

/** The one of the button: what the person chose comes before what the team did. */
export function mainAction(actions: readonly ProjectAction[]): ProjectAction | null {
  const chosen = actions.filter((own) => own.main);
  return chosen.find((own) => own.owner === "person") ?? chosen[0] ?? actions[0] ?? null;
}

/** An empty one, with the first shortcut that nobody uses. */
export function newAction(id: string, others: readonly ProjectAction[]): ProjectActionDraft {
  const free = SHORTCUT_DIGITS.find((digit) => others.every((own) => own.shortcut !== digit));
  return {
    id,
    owner: "team",
    name: "",
    command: "",
    icon: "play",
    shortcut: free ?? null,
    main: others.length === 0,
    onNewCopy: false,
  };
}

/** Actions that would prepare a new copy, and that nobody let run yet. */
export function waitingForCopies(actions: readonly ProjectAction[]): ProjectAction[] {
  return actions.filter((own) => own.onNewCopy && !own.trusted);
}
