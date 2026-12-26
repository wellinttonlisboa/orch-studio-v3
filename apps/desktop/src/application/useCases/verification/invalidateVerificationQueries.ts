import type { QueryClient } from "@tanstack/react-query";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { CardJourneyStep } from "@/domain/board/cardJourneyStep";

export async function invalidateVerificationGateQueries(
  queryClient: QueryClient,
  projectId: string,
  kind: TransportKind,
  stage?: CardJourneyStep,
): Promise<void> {
  const tasks = [
    queryClient.invalidateQueries({ queryKey: ["verificationGates", projectId, kind] }),
  ];
  if (stage) {
    tasks.push(
      queryClient.invalidateQueries({
        queryKey: ["verificationGates", projectId, stage, kind],
      }),
    );
  }
  await Promise.all(tasks);
}

export async function invalidateVerificationRunQueries(
  queryClient: QueryClient,
  projectId: string,
  cardId: string,
  transportKind: TransportKind,
  boardKind: TransportKind,
  stage?: CardJourneyStep,
): Promise<void> {
  const tasks = [
    queryClient.invalidateQueries({
      queryKey: ["verificationRuns", projectId, cardId, transportKind],
    }),
    queryClient.invalidateQueries({ queryKey: ["journal-entries"] }),
    queryClient.invalidateQueries({
      queryKey: ["cardJourney", projectId, cardId, boardKind],
    }),
    queryClient.invalidateQueries({
      queryKey: ["boardProjection", projectId, boardKind],
    }),
  ];
  if (stage) {
    tasks.push(
      queryClient.invalidateQueries({
        queryKey: ["verificationRuns", projectId, cardId, stage, transportKind],
      }),
    );
  }
  await Promise.all(tasks);
}
