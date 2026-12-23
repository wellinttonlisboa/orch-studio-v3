import type { AgentCapabilities } from "@/domain/agent/capabilities";

/** A detected agent CLI installation. */
export interface DetectedAgent {
  /** Stable kind key (`claude_code`, `cursor_cli`, …). */
  kind: string;
  /** Display label for UI. */
  displayName: string;
  /** Resolved executable path when found on PATH. */
  executablePath: string | null;
  /** Parsed `--version` output when probing succeeded. */
  version: string | null;
  /** Whether the binary was found. */
  installed: boolean;
  /** Declared capabilities for this adapter. */
  capabilities: AgentCapabilities;
}
