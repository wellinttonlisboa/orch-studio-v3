/** Live CLI quota probe snapshot. */
export interface ProviderQuotaSnapshot {
  providerId: string;
  displayName: string;
  window5hUsedPct: number | null;
  windowWeeklyUsedPct: number | null;
  remainingBalanceUsdMicros: number | null;
  status: string;
  resetAtUnixMs: number | null;
  collectedAtUnixMs: number;
}
