/** Interactive PTY session bound to scope, project, and optional card or agent. */
export interface TerminalSession {
  id: string;
  title: string;
  cliProvider: string;
  scope: string;
  projectId: string | null;
  cardId: string | null;
  workingDirectory: string;
  state: string;
  exitCode: number | null;
  createdAtUnixMs: number;
  agentSlug: string | null;
}
