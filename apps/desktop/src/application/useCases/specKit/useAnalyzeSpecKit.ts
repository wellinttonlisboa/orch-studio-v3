import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { specKitQueryKeys } from "@/application/useCases/specKit/specKitQueryKeys";
import type { SpecAnalyzeReport } from "@/domain/specKit/specKit";

export function useAnalyzeSpecKit(projectId: string, cardId: string) {
  const { specKit } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => specKit.analyzeSpecs(projectId, cardId),
    onSuccess: (report) => {
      queryClient.setQueryData(specKitQueryKeys.analyze(projectId, cardId, specKit.kind), report);
    },
  });
}

export function useSpecKitAnalyzeReport(projectId: string, cardId: string) {
  const { specKit } = useGateways();
  return useQuery<SpecAnalyzeReport | undefined>({
    queryKey: specKitQueryKeys.analyze(projectId, cardId, specKit.kind),
    enabled: false,
    queryFn: async () => undefined,
    staleTime: Number.POSITIVE_INFINITY,
  });
}
