import { useMemo } from "react";
import { useGateways } from "@/application/gateways";
import { useListAgentProfiles } from "@/application/useCases/agentProfile/useListAgentProfiles";
import { useListProjectAgentProfiles } from "@/application/useCases/agentProfile/useListProjectAgentProfiles";
import type { AgentProfile } from "@/domain/agentProfile/agentProfile";
import type { FeatureScope } from "@/domain/scope/featureScope";

export function useTerminalAgentProfiles(
  scope: FeatureScope,
  activeProjectId: string | null,
  canUseProjectScope: boolean,
) {
  const { agentProfile } = useGateways();
  const useProjectScope = scope === "project" && canUseProjectScope && Boolean(activeProjectId);
  const globalQuery = useListAgentProfiles(true);
  const projectQuery = useListProjectAgentProfiles(activeProjectId ?? "", useProjectScope);

  const profiles: AgentProfile[] = useMemo(() => {
    if (useProjectScope) {
      return (projectQuery.data ?? []).map((row) => row.profile);
    }
    return globalQuery.data ?? [];
  }, [globalQuery.data, projectQuery.data, useProjectScope]);

  const isLoading = useProjectScope ? projectQuery.isLoading : globalQuery.isLoading;

  return {
    profiles,
    isLoading,
    kind: agentProfile.kind,
  };
}
