import type { SystemHealth } from "@/domain/system/health";
import type { TerminalCommand } from "@/domain/system/terminalCommand";

export type TransportKind = "electron" | "http";

/** Port for the health of the system and its command in the terminal. */
export interface SystemGateway {
  readonly kind: TransportKind;
  getSystemHealth(): Promise<SystemHealth>;
  getTerminalCommand(): Promise<TerminalCommand>;
  installTerminalCommand(name: string): Promise<TerminalCommand>;
  removeTerminalCommand(): Promise<TerminalCommand>;
}
