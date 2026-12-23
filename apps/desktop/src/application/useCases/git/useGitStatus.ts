import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useGitStatus(projectId: string | null) {
  const { git } = useGateways();
  return useQuery({
    queryKey: ["git-status", projectId, git.kind],
    enabled: Boolean(projectId),
    queryFn: () => git.getStatus(projectId as string),
  });
}
