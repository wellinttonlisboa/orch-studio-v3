import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { CardWorkStage } from "@/domain/board/cardStage";

export function useCardVerificationRuns(
  projectId: string | null,
  cardId: string | null,
  stage: CardWorkStage | null,
) {
  const { verification } = useGateways();

  return useQuery({
    queryKey: ["verificationRuns", projectId, cardId, stage, verification.kind],
    enabled: Boolean(projectId) && Boolean(cardId),
    queryFn: () =>
      verification.listCardVerificationRuns(
        projectId as string,
        cardId as string,
        stage ?? undefined,
      ),
  });
}
