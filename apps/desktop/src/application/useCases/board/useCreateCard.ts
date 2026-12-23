import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useCreateCard(projectId: string | null) {
  const { board } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (title: string) => board.createCard(projectId as string, title),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["board", projectId, board.kind] });
    },
  });
}
