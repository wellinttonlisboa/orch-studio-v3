/** Global executable agent profile. */
export interface AgentProfile {
  id: string;
  slug: string;
  name: string;
  role: string;
  providerId: string;
  modelId: string;
  reasoningEffort: string;
  permissionCeiling: string;
  stageBindings: string[];
  skillIds: string[];
  allowedMcpServers: string[];
  systemInstructions: string | null;
  isBuiltin: boolean;
}

/** Project-scoped profile after merge. */
export interface EffectiveAgentProfile {
  profile: AgentProfile;
  source: "inherited" | "project_override";
}
