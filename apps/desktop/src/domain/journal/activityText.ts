/** Words of a person or of a program, or a message of the app that the screen translates. */
export type ActivityText =
  | { kind: "written"; text: string }
  | { kind: "message"; code: string; values: Record<string, string> };
