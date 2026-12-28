import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

type InitArgs = {
  path: string;
  displayName?: string;
};

export function useInitializeProject() {
  const { project } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ path, displayName }: InitArgs) => project.initializeProject(path, displayName),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["projects"] });
    },
  });
}
