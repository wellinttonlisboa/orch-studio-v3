import { useCallback } from "react";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";

/** Gives the name of a CLI from its slug. */
export function useCliName(): (slug: string) => string {
  const agents = useDetectedAgents().data?.agents;
  return useCallback(
    (slug) => agents?.find((agent) => agent.kind === slug)?.displayName ?? slug,
    [agents],
  );
}
