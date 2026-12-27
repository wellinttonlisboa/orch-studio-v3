export type TerminalCommandState =
  "unsupported" | "not_installed" | "name_taken" | "off_path" | "ready";

/** The command of Code Studio in the terminal of the person. */
export type TerminalCommand = {
  name: string;
  state: TerminalCommandState;
  /** Where it is, or would be. */
  place: string;
  /** Program that already has the name. */
  otherProgram: string | null;
  /** Line that makes the terminal find it. */
  pathLine: string;
  version: string;
};

/** Offered when another program has the usual name. */
export const OTHER_COMMAND_NAME = "code-studio";
