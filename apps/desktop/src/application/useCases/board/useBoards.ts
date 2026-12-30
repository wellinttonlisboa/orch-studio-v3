import { useQueries } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { Board } from "@/domain/board/board";

/** Boards of several projects, in the same order as the ids. */
export function useBoards(projectIds: string[]): Array<Board | undefined> {
  const { board } = useGateways();
  const queries = useQueries({
    queries: projectIds.map((projectId) => ({
      queryKey: ["board", projectId, board.kind],
      queryFn: () => board.getBoard(projectId),
    })),
  });
  return queries.map((own) => own.data);
}
