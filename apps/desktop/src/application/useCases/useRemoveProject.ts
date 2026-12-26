import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { useUiStore } from "@/stores/uiStore";

export function useRemoveProject() {
  const { project } = useGateways();
  const queryClient = useQueryClient();
  const activeProjectId = useUiStore((s) => s.activeProjectId);
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);

  return useMutation({
    mutationFn: (id: string) => project.removeProject(id),
    onSuccess: async (_, removedId) => {
      if (activeProjectId === removedId) {
        setActiveProjectId(null);
      }
      await queryClient.cancelQueries({ queryKey: ["board", removedId] });
      queryClient.removeQueries({ queryKey: ["board", removedId] });
      await queryClient.invalidateQueries({ queryKey: ["projects", project.kind] });
      await queryClient.invalidateQueries({ queryKey: ["projects", "hub", project.kind] });
    },
  });
}
