import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import {
  projectsHubQueryKey,
  projectsListQueryKey,
} from "@/application/useCases/projects/projectsHubQueryKey";
import type { ProjectGitPolicyInput } from "@/domain/project/projectGitPolicy";

export function useUpdateProjectGitPolicy() {
  const { project } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: { projectId: string; policy: ProjectGitPolicyInput }) =>
      project.updateProjectGitPolicy(input.projectId, input.policy),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: projectsListQueryKey(project.kind) });
      await queryClient.invalidateQueries({ queryKey: projectsHubQueryKey(project.kind) });
    },
  });
}
