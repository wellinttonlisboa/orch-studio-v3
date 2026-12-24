import type { TransportKind } from "@/application/ports/systemGateway";
import type { AgentSession } from "@/domain/agentSession/agentSession";

/** Port for free-form agent chat sessions. */
export interface AgentSessionGateway {
  readonly kind: TransportKind;
  listAgentSessions(projectId: string): Promise<AgentSession[]>;
  createAgentSession(projectId: string, title: string, providerSlug: string): Promise<AgentSession>;
  getAgentSession(projectId: string, sessionId: string): Promise<AgentSession>;
  deleteAgentSession(projectId: string, sessionId: string): Promise<void>;
  sendAgentSessionMessage(
    projectId: string,
    sessionId: string,
    content: string,
  ): Promise<AgentSession>;
  stopAgentSession(projectId: string, sessionId: string): Promise<AgentSession>;
}
