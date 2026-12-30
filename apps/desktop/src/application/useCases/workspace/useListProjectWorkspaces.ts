import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Workspaces that group projects. */
export function useListProjectWorkspaces() {
  const { projectWorkspace } = useGateways();
  return useQuery({
    queryKey: ["project-workspaces", projectWorkspace.kind],
    queryFn: () => projectWorkspace.listWorkspaces(),
  });
}
