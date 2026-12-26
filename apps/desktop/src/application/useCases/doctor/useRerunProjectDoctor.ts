import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { projectsHubQueryKey } from "@/application/useCases/projects/projectsHubQueryKey";

export function useRerunProjectDoctor(projectId: string | null) {
  const { doctor, project } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: () => {
      if (!projectId) {
        throw new Error("projectId required");
      }
      return doctor.rerunProjectDoctor(projectId);
    },
    onSuccess: async (report) => {
      await queryClient.setQueryData(["doctor-report", doctor.kind, projectId], report);
      await queryClient.invalidateQueries({ queryKey: projectsHubQueryKey(project.kind) });
    },
  });
}
