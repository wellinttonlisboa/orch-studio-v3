/** What solves a problem that was found. */
export type CheckRemedy =
  | "prepare_project"
  | "create_agent_rules"
  | "create_constitution"
  | "create_repository"
  | "choose_base_branch"
  | "choose_folder"
  | "open_config"
  | "open_mcp"
  | "open_terminal"
  | "see_agents";

const AUTOMATIC: ReadonlySet<CheckRemedy> = new Set([
  "prepare_project",
  "create_agent_rules",
  "create_constitution",
  "create_repository",
]);

/** Whether the app does it alone. The others need a person. */
export function isAutomatic(remedy: CheckRemedy): boolean {
  return AUTOMATIC.has(remedy);
}
