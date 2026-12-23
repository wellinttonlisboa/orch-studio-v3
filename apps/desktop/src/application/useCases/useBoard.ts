import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { CardStatus } from "@/domain/board/cardStatus";

export function useBoard(projectId: string | null) {
  const { board } = useGateways();
  return useQuery({
    queryKey: ["board", projectId, board.kind],
    enabled: Boolean(projectId),
    queryFn: () => board.getBoard(projectId as string),
  });
}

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

export function useUpdateCard(projectId: string | null) {
  const { board } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: { cardId: string; title: string }) =>
      board.updateCard(projectId as string, input.cardId, input.title),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["board", projectId, board.kind] });
    },
  });
}

export function useMoveCard(projectId: string | null) {
  const { board } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: { cardId: string; status: CardStatus }) =>
      board.moveCard(projectId as string, input.cardId, input.status),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["board", projectId, board.kind] });
    },
  });
}

export function useDeleteCard(projectId: string | null) {
  const { board } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (cardId: string) => board.deleteCard(projectId as string, cardId),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["board", projectId, board.kind] });
    },
  });
}
