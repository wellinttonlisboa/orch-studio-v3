/** Colors that go with white letters. */
export const PROJECT_COLORS = [
  "violet",
  "blue",
  "cyan",
  "green",
  "amber",
  "red",
  "pink",
  "slate",
] as const;

export type ProjectColor = (typeof PROJECT_COLORS)[number];

/** How a project is told from the others at a glance. */
export type ProjectIcon =
  | { type: "initials"; text: string; color: ProjectColor }
  | { type: "emoji"; text: string; color: ProjectColor }
  /** `data` is a `data:` address with a small picture. */
  | { type: "image"; data: string };

/** The first letters of two words, or two letters of one. */
export function initialsOf(name: string): string {
  const words = name.split(/[^\p{L}\p{N}]+/u).filter(Boolean);
  const [first = "?", second] = words;
  const letters = second ? [...first].slice(0, 1).concat([...second].slice(0, 1)) : [...first];
  return letters.slice(0, 2).join("").toUpperCase();
}

/** The same project always gets the same color. */
export function colorOf(projectId: string): ProjectColor {
  let sum = 0;
  for (const letter of projectId) {
    sum = (sum * 31 + (letter.codePointAt(0) ?? 0)) % 9973;
  }
  return PROJECT_COLORS[sum % PROJECT_COLORS.length] ?? "violet";
}

/** The icon that the person chose, or one made from the name. */
export function iconOf(project: {
  id: string;
  displayName: string;
  icon: ProjectIcon | null;
}): ProjectIcon {
  return (
    project.icon ?? {
      type: "initials",
      text: initialsOf(project.displayName),
      color: colorOf(project.id),
    }
  );
}
