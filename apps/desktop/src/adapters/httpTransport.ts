import type { StudioTransport } from "@/application/ports";
import type { DetectedAgentDto_Serialize, ProjectDto, SystemHealthDto } from "@/generated/bindings";

const defaultBaseUrl = "http://127.0.0.1:9470";

function apiUrl(path: string, baseUrl: string): string {
  return `${baseUrl.replace(/\/$/, "")}${path}`;
}

async function getJson<T>(url: string): Promise<T> {
  const response = await fetch(url, {
    headers: { Accept: "application/json" },
  });
  if (!response.ok) {
    throw new Error(`HTTP ${response.status} for ${url}`);
  }
  return (await response.json()) as T;
}

/** HTTP adapter for browser / Vite dev against `orch-server`. */
export function createHttpTransport(
  baseUrl = import.meta.env.VITE_ORCH_API_URL ?? defaultBaseUrl,
): StudioTransport {
  return {
    kind: "http",

    getSystemHealth() {
      return getJson<SystemHealthDto>(apiUrl("/api/health", baseUrl));
    },

    detectInstalledAgents() {
      return getJson<DetectedAgentDto_Serialize[]>(apiUrl("/api/agents/detected", baseUrl));
    },

    listProjects() {
      return getJson<ProjectDto[]>(apiUrl("/api/projects", baseUrl));
    },
  };
}

export const httpTransport = createHttpTransport();
