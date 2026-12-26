/** Per-provider daily spend slice. */
export interface ProviderUsageSlice {
  providerId: string;
  costUsdMicros: number;
  inputTokens: number;
  outputTokens: number;
}
