import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { CardWorkStage } from "@/domain/board/cardStage";

/** Gates of a stage or, without one, of all. A null stage is not known yet. */
export function useVerificationGates(projectId: string | null, stage?: CardWorkStage | null) {
  const { verification } = useGateways();

  return useQuery({
    queryKey: ["verificationGates", projectId, stage ?? "all", verification.kind],
    enabled: projectId !== null && stage !== null,
    queryFn: () => verification.listVerificationGates(projectId as string, stage ?? undefined),
  });
}
