import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { UsageReportInput } from "@/application/ports/usageGateway";

/** While the sessions of the CLIs are read, the numbers grow. */
const READING_MS = 2_000;
const CALM_MS = 60_000;

export function useUsageReport({ period, projectId }: UsageReportInput, ready = true) {
  const { usage } = useGateways();
  return useQuery({
    queryKey: ["usage", "report", usage.kind, projectId, period],
    enabled: ready,
    queryFn: () => usage.getReport({ period, projectId }),
    // Another period of the same project comes in place of this one, without a jump.
    placeholderData: (last, query) =>
      query?.queryKey[3] === projectId ? keepPreviousData(last) : undefined,
    refetchInterval: (query) => (query.state.data?.history.reading ? READING_MS : CALM_MS),
  });
}
