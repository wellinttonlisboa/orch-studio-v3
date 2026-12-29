import { Folder, GitBranch, type LucideIcon, Sparkles } from "lucide-react";

export type ProjectStartWay = "open" | "clone" | "new";

export type ProjectStartActionVariant = "row" | "tile";

/** Single definition of the three ways to start a project. */
export const PROJECT_START_WAYS: ReadonlyArray<{
  id: ProjectStartWay;
  icon: LucideIcon;
}> = [
  { id: "open", icon: Folder },
  { id: "clone", icon: GitBranch },
  { id: "new", icon: Sparkles },
] as const;

export function projectStartLabelKey(way: ProjectStartWay): string {
  return `home.first.${way}.title`;
}

export function projectStartTextKey(way: ProjectStartWay): string {
  return `home.first.${way}.text`;
}

export function projectStartIcon(way: ProjectStartWay): LucideIcon {
  const match = PROJECT_START_WAYS.find((own) => own.id === way);
  if (!match) {
    throw new Error(`Unknown project start way: ${way}`);
  }
  return match.icon;
}

export function projectStartDialogTextKey(way: ProjectStartWay): string {
  return `projects.add.${way}.text`;
}

export function projectStartDialogActionKey(way: ProjectStartWay): string {
  return `projects.add.${way}.action`;
}

export function projectStartDialogBusyKey(way: ProjectStartWay): string {
  return `projects.add.${way}.busy`;
}
