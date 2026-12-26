import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { CardJourneyStep } from "@/domain/board/cardJourneyStep";

export function useVerificationGates(projectId: string | null, stage: CardJourneyStep | null) {
  const { verification } = useGateways();

  return useQuery({
    queryKey: ["verificationGates", projectId, stage, verification.kind],
    enabled: Boolean(projectId) && Boolean(stage),
    queryFn: () =>
      verification.listVerificationGates(projectId as string, stage as CardJourneyStep),
  });
}
