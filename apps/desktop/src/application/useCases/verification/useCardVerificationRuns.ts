import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { CardJourneyStep } from "@/domain/board/cardJourneyStep";

export function useCardVerificationRuns(
  projectId: string | null,
  cardId: string | null,
  stage: CardJourneyStep | null,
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
