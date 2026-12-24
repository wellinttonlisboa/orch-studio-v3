export type AgentSessionMessage = {
  role: string;
  content: string;
  createdAtUnixMs: number;
};

export type AgentSession = {
  id: string;
  projectId: string;
  title: string;
  providerSlug: string;
  status: string;
  messages: AgentSessionMessage[];
  createdAtUnixMs: number;
  updatedAtUnixMs: number;
};
