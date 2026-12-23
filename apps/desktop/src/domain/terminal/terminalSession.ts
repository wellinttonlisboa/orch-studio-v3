/** Interactive PTY session bound to a project and optional agent. */
export interface TerminalSession {
  id: string;
  agentSlug: string | null;
  state: string;
}
