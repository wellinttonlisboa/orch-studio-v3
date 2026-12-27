import type { SystemHealth } from "@/domain/system/health";
import type { TerminalCommand } from "@/domain/system/terminalCommand";

export type TransportKind = "electron" | "http";

/** Port for the health of the system and its command in the terminal. */
export interface SystemGateway {
  readonly kind: TransportKind;
  getSystemHealth(): Promise<SystemHealth>;
  /** Holds new work back while the app waits for its agents to end, or not anymore. */
  setClosing(near: boolean): Promise<void>;
  getTerminalCommand(): Promise<TerminalCommand>;
  installTerminalCommand(name: string): Promise<TerminalCommand>;
  removeTerminalCommand(): Promise<TerminalCommand>;
}
