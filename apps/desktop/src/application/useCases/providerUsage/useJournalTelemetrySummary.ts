import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { UsageWindow } from "@/domain/providerUsage/usageWindow";

export function useJournalTelemetrySummary(input: {
  window: UsageWindow;
  projectId?: string | null;
  agentProfileId?: string | null;
  stage?: string | null;
}) {
  const { providerUsage } = useGateways();
  return useQuery({
    queryKey: [
      "providerUsage",
      "journalTelemetry",
      providerUsage.kind,
      input.window,
      input.projectId ?? null,
      input.agentProfileId ?? null,
      input.stage ?? null,
    ],
    queryFn: () => providerUsage.getJournalTelemetrySummary(input),
  });
}
