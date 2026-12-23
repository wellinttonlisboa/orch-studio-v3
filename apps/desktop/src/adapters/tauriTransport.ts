import type { StudioTransport } from "@/application/ports";
import { commands } from "@/generated/bindings";

/** Tauri v2 invoke adapter (desktop shell). */
export const tauriTransport: StudioTransport = {
  kind: "tauri_ipc",

  async getSystemHealth() {
    return commands.getSystemHealth();
  },

  async detectInstalledAgents() {
    return commands.detectInstalledAgents();
  },

  async listProjects() {
    return commands.listProjects();
  },
};
