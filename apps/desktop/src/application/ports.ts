import type { DetectedAgentDto_Serialize, ProjectDto, SystemHealthDto } from "@/generated/bindings";

/** Hexagonal port — how the shell reaches Orch application use cases. */
export interface StudioTransport {
  /** Active transport identifier for the status bar. */
  readonly kind: "tauri_ipc" | "http";

  /** Same contract as `get_system_health` / `GET /api/health`. */
  getSystemHealth(): Promise<SystemHealthDto>;

  /** Same contract as `detect_installed_agents` / `GET /api/agents/detected`. */
  detectInstalledAgents(): Promise<DetectedAgentDto_Serialize[]>;

  /** Same contract as `list_projects` / `GET /api/projects`. */
  listProjects(): Promise<ProjectDto[]>;
}

export type { DetectedAgentDto_Serialize, ProjectDto, SystemHealthDto };
