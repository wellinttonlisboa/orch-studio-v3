import type { JournalTelemetryBucket } from "@/domain/journal/journalTelemetryBucket";
import type { UsageWindow } from "@/domain/journal/usageWindow";

/** Journal telemetry roll-up for filter rail context. */
export interface JournalTelemetrySummary {
  window: UsageWindow;
  byAgentProfile: JournalTelemetryBucket[];
  byStage: JournalTelemetryBucket[];
}
