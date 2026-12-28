import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { UsageReportInput } from "@/application/ports/usageGateway";

/** While the sessions of the CLIs are read, the numbers grow. */
const READING_MS = 2_000;
const CALM_MS = 60_000;

export function useUsageReport(input: UsageReportInput, ready = true) {
  const { usage } = useGateways();
  const { period, projectId, providers = [] } = input;
  return useQuery({
    queryKey: ["usage", "report", usage.kind, projectId, period, providers],
    enabled: ready,
    queryFn: () => usage.getReport(input),
    // Another period or other CLIs of the same project come in place of this one, without a jump.
    placeholderData: (last, query) =>
      query?.queryKey[3] === projectId ? keepPreviousData(last) : undefined,
    refetchInterval: (query) => (query.state.data?.history.reading ? READING_MS : CALM_MS),
  });
}
