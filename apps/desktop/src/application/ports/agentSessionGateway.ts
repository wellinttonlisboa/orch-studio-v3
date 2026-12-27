import type { TransportKind } from "@/application/ports/systemGateway";
import type { AgentRunSummary } from "@/domain/agentRun/agentRun";
import type { AgentSession } from "@/domain/agentSession/agentSession";
import type { PermissionMode } from "@/domain/permissions/interactiveApproval";

/** Who answers, and what it may do without asking. */
export type SessionAgent = { providerSlug: string; permission: PermissionMode };

/** Port for conversations with an agent about a project. */
export interface AgentSessionGateway {
  readonly kind: TransportKind;
  listAgentSessions(projectId: string): Promise<AgentSession[]>;
  createAgentSession(projectId: string, title: string, agent: SessionAgent): Promise<AgentSession>;
  getAgentSession(projectId: string, sessionId: string): Promise<AgentSession>;
  deleteAgentSession(projectId: string, sessionId: string): Promise<void>;
  /** Returns when the agent begins. Its choice stays for the next messages. */
  sendAgentSessionMessage(
    projectId: string,
    sessionId: string,
    content: string,
    agent: SessionAgent,
  ): Promise<AgentSession>;
  stopAgentSession(projectId: string, sessionId: string): Promise<AgentSession>;
  /** Runs that ended, newest first. */
  listRuns(projectId: string, sessionId: string): Promise<AgentRunSummary[]>;
}
