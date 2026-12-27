import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";

/** Whether a CLI takes pictures. One that is not known yet gets the benefit of the doubt. */
export function useSeesImages(providerSlug: string): boolean {
  const agents = useDetectedAgents().data?.agents;
  const own = agents?.find((agent) => agent.kind === providerSlug);
  return own?.capabilityProfile.capabilities.images ?? true;
}
