import { FolderOpen, FolderPlus, GitBranch, type LucideIcon } from "lucide-react";

export type ProjectStartWay = "open" | "clone" | "new";

export type ProjectStartActionVariant = "row" | "tile";

/** Single definition of the three ways to start a project. */
export const PROJECT_START_WAYS: ReadonlyArray<{
  id: ProjectStartWay;
  icon: LucideIcon;
}> = [
  { id: "open", icon: FolderOpen },
  { id: "clone", icon: GitBranch },
  { id: "new", icon: FolderPlus },
] as const;

export function projectStartLabelKey(way: ProjectStartWay): string {
  return `home.first.${way}.title`;
}

export function projectStartTextKey(way: ProjectStartWay): string {
  return `home.first.${way}.text`;
}
