import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { settingsQueryKeys } from "@/application/useCases/settings/settingsQueryKeys";

/** Git of a project or, with null, of every project. */
export function useGitSettings(projectId: string | null) {
  const { project } = useGateways();
  return useQuery({
    queryKey: settingsQueryKeys.gitOf(projectId, project.kind),
    queryFn: () => project.getGitSettings(projectId),
  });
}
