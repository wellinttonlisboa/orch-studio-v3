import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { CreateStandaloneRagProjectInput } from "@/domain/rag/rag";

export function useCreateStandaloneRagProject() {
  const { project, rag } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: CreateStandaloneRagProjectInput) => rag.createStandaloneRagProject(input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["projects", project.kind] });
    },
  });
}
