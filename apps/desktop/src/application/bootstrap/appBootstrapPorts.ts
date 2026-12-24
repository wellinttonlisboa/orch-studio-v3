import type { InstalledAgentsSnapshot } from "@/domain/agent/installedAgentsSnapshot";
import type { Project } from "@/domain/project/project";
import type { AppSettings } from "@/domain/settings/appSettings";
import type { SystemHealth } from "@/domain/system/health";

/** Outbound reads performed during splash bootstrap (domain types only). */
export type AppBootstrapPorts = {
  transportKind: string;
  getSystemHealth(): Promise<SystemHealth>;
  getAppSettings(): Promise<AppSettings>;
  listProjects(): Promise<Project[]>;
  detectInstalledAgents(): Promise<InstalledAgentsSnapshot>;
};
