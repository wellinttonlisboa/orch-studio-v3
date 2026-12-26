import type {
  JournalTelemetrySummary,
  ProviderUsageOverview,
} from "@/domain/providerUsage/providerUsageOverview";
import type { UsagePrivacySettings } from "@/domain/providerUsage/usagePrivacySettings";
import type { UsageWindow } from "@/domain/providerUsage/usageWindow";
import type {
  JournalTelemetrySummaryDto,
  ProviderUsageOverviewDto,
  UsagePrivacySettingsDto,
} from "@/infrastructure/generated/bindings";

export function mapUsagePrivacySettings(dto: UsagePrivacySettingsDto): UsagePrivacySettings {
  return {
    redactVaultSecrets: dto.redact_vault_secrets,
    quotaPollingEnabled: dto.quota_polling_enabled,
    quotaPollingIntervalSecs: dto.quota_polling_interval_secs,
  };
}

export function toUsagePrivacySettingsBody(
  settings: UsagePrivacySettings,
): UsagePrivacySettingsDto {
  return {
    redact_vault_secrets: settings.redactVaultSecrets,
    quota_polling_enabled: settings.quotaPollingEnabled,
    quota_polling_interval_secs: settings.quotaPollingIntervalSecs,
  };
}

export function mapProviderUsageOverview(dto: ProviderUsageOverviewDto): ProviderUsageOverview {
  return {
    window: dto.window as UsageWindow,
    dailySeries: dto.daily_series.map((day) => ({
      date: day.date,
      costUsdMicros: day.cost_usd_micros,
      inputTokens: day.input_tokens,
      outputTokens: day.output_tokens,
      providerBreakdown: day.provider_breakdown.map((slice) => ({
        providerId: slice.provider_id,
        costUsdMicros: slice.cost_usd_micros,
        inputTokens: slice.input_tokens,
        outputTokens: slice.output_tokens,
      })),
    })),
    quotaSnapshots: dto.quota_snapshots.map((row) => ({
      providerId: row.provider_id,
      displayName: row.display_name,
      window5hUsedPct: row.window_5h_used_pct ?? null,
      windowWeeklyUsedPct: row.window_weekly_used_pct ?? null,
      remainingBalanceUsdMicros: row.remaining_balance_usd_micros ?? null,
      status: row.status,
      resetAtUnixMs: row.reset_at_unix_ms ?? null,
      collectedAtUnixMs: row.collected_at_unix_ms,
    })),
  };
}

export function mapJournalTelemetrySummary(
  dto: JournalTelemetrySummaryDto,
): JournalTelemetrySummary {
  const bucket = (row: JournalTelemetrySummaryDto["by_agent_profile"][number]) => ({
    key: row.key,
    runCount: row.run_count,
    successRateBasisPoints: row.success_rate_basis_points,
    totalDurationMs: row.total_duration_ms,
    totalInputTokens: row.total_input_tokens,
    totalOutputTokens: row.total_output_tokens,
    totalCostUsdMicros: row.total_cost_usd_micros,
  });
  return {
    window: dto.window as UsageWindow,
    byAgentProfile: dto.by_agent_profile.map(bucket),
    byStage: dto.by_stage.map(bucket),
  };
}
