import type { AgentSessionGateway } from "@/application/ports/agentSessionGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import { mapAgentSession } from "@/infrastructure/transport/mappers/agentSessionMapper";

export function createTauriAgentSessionGateway(kind: TransportKind): AgentSessionGateway {
  return {
    kind,
    async listAgentSessions(projectId) {
      const dto = await commands.listAgentSessions(projectId);
      return dto.map(mapAgentSession);
    },
    async createAgentSession(projectId, title, providerSlug) {
      const dto = await commands.createAgentSession(projectId, title, providerSlug);
      return mapAgentSession(dto);
    },
    async getAgentSession(projectId, sessionId) {
      const dto = await commands.getAgentSession(projectId, sessionId);
      return mapAgentSession(dto);
    },
    async deleteAgentSession(projectId, sessionId) {
      await commands.deleteAgentSession(projectId, sessionId);
    },
    async sendAgentSessionMessage(projectId, sessionId, content) {
      const dto = await commands.sendAgentSessionMessage(projectId, sessionId, content);
      return mapAgentSession(dto);
    },
    async stopAgentSession(projectId, sessionId) {
      const dto = await commands.stopAgentSession(projectId, sessionId);
      return mapAgentSession(dto);
    },
  };
}
