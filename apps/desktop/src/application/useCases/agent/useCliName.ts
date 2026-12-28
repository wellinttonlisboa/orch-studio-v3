import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";

/** Name of a CLI as the person knows it. */
export function useCliName(): (kind: string | null) => string {
  const agents = useDetectedAgents().data?.agents;
  return (kind) => agents?.find((own) => own.kind === kind)?.displayName ?? kind ?? "";
}
