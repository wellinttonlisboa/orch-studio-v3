import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { UsageWindow } from "@/domain/journal/usageWindow";

export function useJournalTelemetrySummary(input: {
  window: UsageWindow;
  projectId?: string | null;
  agentProfileId?: string | null;
  stage?: string | null;
}) {
  const { usage } = useGateways();
  return useQuery({
    queryKey: [
      "usage",
      "journalTelemetry",
      usage.kind,
      input.window,
      input.projectId ?? null,
      input.agentProfileId ?? null,
      input.stage ?? null,
    ],
    queryFn: () => usage.getJournalTelemetrySummary(input),
  });
}
