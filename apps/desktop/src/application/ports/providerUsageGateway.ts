import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  JournalTelemetrySummary,
  ProviderUsageOverview,
} from "@/domain/providerUsage/providerUsageOverview";
import type { UsagePrivacySettings } from "@/domain/providerUsage/usagePrivacySettings";
import type { UsageWindow } from "@/domain/providerUsage/usageWindow";

export type ProviderUsageOverviewInput = {
  window: UsageWindow;
  projectId?: string | null;
};

export type JournalTelemetrySummaryInput = {
  window: UsageWindow;
  projectId?: string | null;
  agentProfileId?: string | null;
  stage?: string | null;
};

export interface ProviderUsageGateway {
  readonly kind: TransportKind;
  getUsagePrivacySettings(): Promise<UsagePrivacySettings>;
  updateUsagePrivacySettings(settings: UsagePrivacySettings): Promise<UsagePrivacySettings>;
  getProviderUsageOverview(input: ProviderUsageOverviewInput): Promise<ProviderUsageOverview>;
  getJournalTelemetrySummary(input: JournalTelemetrySummaryInput): Promise<JournalTelemetrySummary>;
}
