import type { AppBootstrapPorts } from "@/application/bootstrap/appBootstrapPorts";
import type { Gateways } from "@/application/gateways";

/** Maps wired gateways to bootstrap outbound reads. */
export function createBootstrapPorts(gateways: Gateways): AppBootstrapPorts {
  const transportKind = gateways.system.kind;
  return {
    transportKind,
    getSystemHealth: () => gateways.system.getSystemHealth(),
    getAppSettings: () => gateways.settings.getAppSettings(),
    listProjects: () => gateways.project.listProjects(),
    detectInstalledAgents: () => gateways.agent.detectInstalledAgents(),
  };
}
