import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

type InitArgs = {
  path: string;
  displayName?: string;
  initGit?: boolean;
};

export function useInitializeProject() {
  const { project } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ path, displayName, initGit }: InitArgs) =>
      project.initializeProject(path, { displayName, initGit }),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["projects"] });
    },
  });
}
