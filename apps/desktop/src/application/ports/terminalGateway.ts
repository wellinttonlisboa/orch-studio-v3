import type { TransportKind } from "@/application/ports/systemGateway";
import type { TerminalSession } from "@/domain/terminal/terminalSession";

export type StartTerminalSessionInput = {
  projectId?: string | null;
  workingDirectory?: string | null;
  agentSlug?: string | null;
  cliProvider?: string | null;
  title?: string | null;
  scope?: string | null;
  cardId?: string | null;
};

/** Port for interactive terminal sessions. */
export interface TerminalGateway {
  readonly kind: TransportKind;
  listSessions(): Promise<TerminalSession[]>;
  getSession(sessionId: string): Promise<TerminalSession>;
  startSession(input: StartTerminalSessionInput): Promise<TerminalSession>;
  writeInput(sessionId: string, data: string): Promise<void>;
  resize(sessionId: string, rows: number, cols: number): Promise<void>;
  stop(sessionId: string): Promise<void>;
  /** Subscribes to PTY output; returns an unsubscribe function. */
  subscribeOutput(sessionId: string, onChunk: (text: string) => void): () => void;
}
