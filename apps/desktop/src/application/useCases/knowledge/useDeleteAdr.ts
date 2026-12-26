import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useDeleteAdr(projectId: string | null) {
  const { knowledge } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (adrId: string) => knowledge.deleteAdr(projectId as string, adrId),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["adrs", projectId, knowledge.kind] });
    },
  });
}
