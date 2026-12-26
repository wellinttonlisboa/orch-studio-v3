import type { QueryClient } from "@tanstack/react-query";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { CardWorkStage } from "@/domain/board/cardStage";

export async function invalidateVerificationGateQueries(
  queryClient: QueryClient,
  projectId: string,
  _kind: TransportKind,
  _stage?: CardWorkStage,
): Promise<void> {
  await queryClient.invalidateQueries({ queryKey: ["verificationGates", projectId] });
}

export async function invalidateVerificationRunQueries(
  queryClient: QueryClient,
  projectId: string,
  cardId: string,
  _transportKind: TransportKind,
  boardKind: TransportKind,
): Promise<void> {
  await Promise.all([
    queryClient.invalidateQueries({ queryKey: ["verificationRuns", projectId, cardId] }),
    queryClient.invalidateQueries({ queryKey: ["journal-entries"] }),
    queryClient.invalidateQueries({
      queryKey: ["cardJourney", projectId, cardId, boardKind],
    }),
    queryClient.invalidateQueries({
      queryKey: ["boardProjection", projectId, boardKind],
    }),
  ]);
}
