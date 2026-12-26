import type { TransportKind } from "@/application/ports/systemGateway";
import type { AgentProfile, EffectiveAgentProfile } from "@/domain/agentProfile/agentProfile";
import type { ProviderModelCatalog } from "@/domain/agentProfile/providerModelCatalog";
import type { StageAgents } from "@/domain/agentProfile/stageAgents";

export interface AgentProfileGateway {
  readonly kind: TransportKind;
  listAgentProfiles(): Promise<AgentProfile[]>;
  createAgentProfile(profile: AgentProfile): Promise<AgentProfile>;
  updateAgentProfile(profile: AgentProfile): Promise<AgentProfile>;
  deleteAgentProfile(slug: string): Promise<void>;
  listProjectAgentProfiles(projectId: string): Promise<EffectiveAgentProfile[]>;
  saveProjectAgentOverride(
    projectId: string,
    slug: string,
    patch: Partial<AgentProfile>,
  ): Promise<EffectiveAgentProfile>;
  clearProjectAgentOverride(projectId: string, slug: string): Promise<EffectiveAgentProfile>;
  listProviderModelCatalog(): Promise<ProviderModelCatalog[]>;
  /** Without a project, the agents picked for every project. */
  getStageAgents(projectId: string | null): Promise<StageAgents>;
  saveStageAgents(projectId: string | null, agents: StageAgents): Promise<StageAgents>;
}
