import type { TransportKind } from "@/application/ports/systemGateway";
import type { Terminal, TerminalPlace } from "@/domain/terminal/terminal";

export type TerminalListener = {
  /** The end of what it wrote until now. It comes again when the connection was lost. */
  onPast: (bytes: Uint8Array) => void;
  onOutput: (bytes: Uint8Array) => void;
  onEnded: () => void;
};

/** Port for the terminals of the computer. */
export interface TerminalGateway {
  readonly kind: TransportKind;
  list(): Promise<Terminal[]>;
  open(place: TerminalPlace): Promise<Terminal>;
  /** Types into one. What is typed arrives in order. */
  write(terminalId: string, data: string): Promise<void>;
  resize(terminalId: string, rows: number, cols: number): Promise<void>;
  /** Stops what works in it, and forgets it. */
  close(terminalId: string): Promise<void>;
  /** Stops every terminal of a card worktree. */
  closeCard(projectId: string, cardId: string): Promise<void>;
  /** Follows one until the returned function is called. */
  follow(terminalId: string, listener: TerminalListener): () => void;
}
