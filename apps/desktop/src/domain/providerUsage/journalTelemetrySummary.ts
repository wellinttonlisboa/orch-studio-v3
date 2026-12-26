import type { JournalTelemetryBucket } from "@/domain/providerUsage/journalTelemetryBucket";
import type { UsageWindow } from "@/domain/providerUsage/usageWindow";

/** Journal telemetry roll-up for filter rail context. */
export interface JournalTelemetrySummary {
  window: UsageWindow;
  byAgentProfile: JournalTelemetryBucket[];
  byStage: JournalTelemetryBucket[];
}
