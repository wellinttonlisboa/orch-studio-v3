import type { ProviderUsageSlice } from "@/domain/providerUsage/providerUsageSlice";

/** One calendar day of aggregated usage. */
export interface DailyUsagePoint {
  date: string;
  costUsdMicros: number;
  inputTokens: number;
  outputTokens: number;
  providerBreakdown: ProviderUsageSlice[];
}
