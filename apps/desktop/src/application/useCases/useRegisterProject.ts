import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useRegisterProject() {
  const { project } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: { path: string; displayName?: string }) =>
      project.registerProject(input.path, input.displayName),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["projects", project.kind] });
      await queryClient.invalidateQueries({ queryKey: ["projects", "hub", project.kind] });
    },
  });
}
