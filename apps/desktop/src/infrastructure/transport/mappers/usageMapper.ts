import type { JournalTelemetrySummary } from "@/domain/journal/journalTelemetrySummary";
import type { UsageWindow } from "@/domain/journal/usageWindow";
import type { PlanLimits } from "@/domain/usage/planLimits";
import type { UsagePrivacySettings } from "@/domain/usage/usagePrivacySettings";
import type {
  CliHistoryPermission,
  NamedUsage,
  UsageAmount,
  UsageReport,
} from "@/domain/usage/usageReport";
import type {
  JournalTelemetrySummaryDto,
  NamedUsageDto,
  PlanLimitsDto,
  UsageAmountDto,
  UsagePrivacySettingsDto,
  UsageReportDto,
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

function amount(dto: UsageAmountDto): UsageAmount {
  return {
    inputTokens: dto.input_tokens ?? 0,
    cachedTokens: dto.cached_tokens ?? 0,
    outputTokens: dto.output_tokens ?? 0,
    costUsd: dto.cost_usd ?? 0,
    savedUsd: dto.saved_usd ?? 0,
  };
}

function named(rows: NamedUsageDto[]): NamedUsage[] {
  return rows.map((row) => ({ id: row.id, amount: amount(row.amount) }));
}

export function mapUsageReport(dto: UsageReportDto): UsageReport {
  return {
    total: amount(dto.total),
    kinds: dto.kinds.map((own) => ({
      kind: own.kind,
      tokens: own.tokens ?? 0,
      costUsd: own.cost_usd ?? 0,
    })),
    providers: dto.providers.map((own) => ({
      id: own.id,
      amount: amount(own.amount),
      lastUsedAtUnixMs: own.last_used_at_unix_ms ?? 0,
    })),
    buckets: dto.buckets.map((bucket) => ({
      startsAtUnixMs: bucket.starts_at_unix_ms ?? 0,
      providers: named(bucket.providers),
    })),
    cards: named(dto.cards),
    conversations: named(dto.conversations),
    stages: named(dto.stages),
    models: dto.models.map((row) => ({
      provider: row.provider,
      model: row.model ?? null,
      amount: amount(row.amount),
    })),
    projects: dto.projects.map((row) => ({
      projectId: row.project_id ?? null,
      name: row.name ?? null,
      amount: amount(row.amount),
      outsideUsd: row.outside_usd ?? 0,
    })),
    gaps: dto.gaps.map((gap) =>
      gap.kind === "unknown_price" ? { ...gap, tokens: gap.tokens ?? 0 } : gap,
    ),
    pricesTakenOn: dto.prices_taken_on,
    history: {
      permission: dto.history.permission as CliHistoryPermission,
      reading: dto.history.reading,
      sessions: dto.history.sessions,
      readAtUnixMs: dto.history.read_at_unix_ms ?? null,
      accounts: dto.history.accounts.map((own) => ({
        provider: own.provider,
        state: own.state,
        readAtUnixMs: own.read_at_unix_ms ?? null,
      })),
    },
  };
}

export function mapPlanLimits(dto: PlanLimitsDto): PlanLimits {
  return {
    provider: dto.provider,
    plan: dto.plan ?? null,
    state: dto.state,
    windows: dto.windows.map((own) => ({
      kind: own.kind,
      model: own.model ?? null,
      usedPercent: own.used_percent ?? 0,
      resetsAtUnixMs: own.resets_at_unix_ms ?? null,
      lengthMinutes: own.length_minutes ?? null,
    })),
    checkedAtUnixMs: dto.checked_at_unix_ms ?? 0,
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
