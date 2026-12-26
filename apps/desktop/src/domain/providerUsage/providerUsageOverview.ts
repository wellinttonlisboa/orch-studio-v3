import type { UsageWindow } from "@/domain/providerUsage/usageWindow";

export type ProviderUsageSlice = {
  providerId: string;
  costUsdMicros: number;
  inputTokens: number;
  outputTokens: number;
};

export type DailyUsagePoint = {
  date: string;
  costUsdMicros: number;
  inputTokens: number;
  outputTokens: number;
  providerBreakdown: ProviderUsageSlice[];
};

export type ProviderQuotaSnapshot = {
  providerId: string;
  displayName: string;
  window5hUsedPct: number | null;
  windowWeeklyUsedPct: number | null;
  remainingBalanceUsdMicros: number | null;
  status: string;
  resetAtUnixMs: number | null;
  collectedAtUnixMs: number;
};

export type ProviderUsageOverview = {
  window: UsageWindow;
  dailySeries: DailyUsagePoint[];
  quotaSnapshots: ProviderQuotaSnapshot[];
};

export type JournalTelemetryBucket = {
  key: string;
  runCount: number;
  successRateBasisPoints: number;
  totalDurationMs: number;
  totalInputTokens: number;
  totalOutputTokens: number;
  totalCostUsdMicros: number;
};

export type JournalTelemetrySummary = {
  window: UsageWindow;
  byAgentProfile: JournalTelemetryBucket[];
  byStage: JournalTelemetryBucket[];
};
