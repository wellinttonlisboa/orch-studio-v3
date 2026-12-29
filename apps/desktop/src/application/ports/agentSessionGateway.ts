import type { TransportKind } from "@/application/ports/systemGateway";
import type { AgentRunSummary, FileChange } from "@/domain/agentRun/agentRun";
import type { AgentSession } from "@/domain/agentSession/agentSession";
import type { NewMessage } from "@/domain/agentSession/attachment";
import type { PermissionMode } from "@/domain/permissions/interactiveApproval";

/** Who answers, and what it may do without asking. */
export type SessionAgent = { providerSlug: string; permission: PermissionMode };

export type SessionCopyChanges = {
  files: FileChange[];
  /** Commits that the agent made. */
  commits: number;
  /** Whether the person began to decide its conflicts. */
  isMerging: boolean;
};

/** Port for conversations with an agent about a project. */
export interface AgentSessionGateway {
  readonly kind: TransportKind;
  listAgentSessions(projectId: string): Promise<AgentSession[]>;
  /** With a copy it works in a branch and a folder of its own. */
  createAgentSession(
    projectId: string,
    title: string,
    agent: SessionAgent,
    separateCopy: boolean,
  ): Promise<AgentSession>;
  getAgentSession(projectId: string, sessionId: string): Promise<AgentSession>;
  deleteAgentSession(projectId: string, sessionId: string): Promise<void>;
  /** Returns when the agent begins. Its choice stays for the next messages. */
  sendAgentSessionMessage(
    projectId: string,
    sessionId: string,
    message: NewMessage,
    agent: SessionAgent,
  ): Promise<AgentSession>;
  /** A picture that came with a message, as a `data:` address. */
  readImage(projectId: string, sessionId: string, imageId: string): Promise<string>;
  /** Asks the agent to sum up what it remembers, which gives it room to go on. */
  sumUpAgentSession(projectId: string, sessionId: string): Promise<AgentSession>;
  /** Asks the agent what is worth to know the next time. */
  learn(projectId: string, sessionId: string): Promise<AgentSession>;
  /** Asks the agent for a summary that another conversation can begin with. */
  writeHandOff(projectId: string, sessionId: string): Promise<AgentSession>;
  /** Goes on with the work in a new conversation, and gives it. The separate copy goes along. */
  continueElsewhere(
    projectId: string,
    sessionId: string,
    next: { title: string; content: string; agent: SessionAgent },
  ): Promise<AgentSession>;
  stopAgentSession(projectId: string, sessionId: string): Promise<AgentSession>;
  /** What a conversation did in its copy of the project. */
  getCopyChanges(sessionId: string): Promise<SessionCopyChanges>;
  /** Ends the copy. Its changes go to the project without a commit, or are lost. */
  closeCopy(sessionId: string, bring: boolean): Promise<void>;
  /** Runs that ended, newest first. */
  listRuns(projectId: string, sessionId: string): Promise<AgentRunSummary[]>;
}
