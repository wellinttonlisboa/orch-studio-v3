import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { CardWorkStage } from "@/domain/board/cardStage";

export function useVerificationGates(projectId: string | null, stage: CardWorkStage | null) {
  const { verification } = useGateways();

  return useQuery({
    queryKey: ["verificationGates", projectId, stage, verification.kind],
    enabled: Boolean(projectId) && Boolean(stage),
    queryFn: () => verification.listVerificationGates(projectId as string, stage as CardWorkStage),
  });
}
