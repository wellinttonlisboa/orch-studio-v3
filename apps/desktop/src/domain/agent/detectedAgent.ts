import type { AgentCapabilityProfile } from "@/domain/agent/capabilityProfile";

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
  /** Probed or fallback capability profile. */
  capabilityProfile: AgentCapabilityProfile;
}
