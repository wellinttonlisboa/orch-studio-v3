/** Aggregated journal telemetry for one dimension key. */
export interface JournalTelemetryBucket {
  key: string;
  runCount: number;
  successRateBasisPoints: number;
  totalDurationMs: number;
  totalInputTokens: number;
  totalOutputTokens: number;
  totalCostUsdMicros: number;
}
