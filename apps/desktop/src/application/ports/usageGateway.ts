import type { TransportKind } from "@/application/ports/systemGateway";
import type { JournalTelemetrySummary } from "@/domain/journal/journalTelemetrySummary";
import type { UsageWindow } from "@/domain/journal/usageWindow";
import type { PlanLimits } from "@/domain/usage/planLimits";
import type { UsagePrivacySettings } from "@/domain/usage/usagePrivacySettings";
import type { UsagePeriod, UsageReport } from "@/domain/usage/usageReport";

export type UsageReportInput = {
  period: UsagePeriod;
  /** None for all of them. */
  projectId: string | null;
  /** CLIs to count. All of them without it. */
  providers?: string[];
};

export type JournalTelemetrySummaryInput = {
  window: UsageWindow;
  projectId?: string | null;
  agentProfileId?: string | null;
  stage?: string | null;
};

export interface UsageGateway {
  readonly kind: TransportKind;
  /** What was read some minutes ago is enough, unless it must be `fresh`. */
  getReport(input: UsageReportInput, fresh?: boolean): Promise<UsageReport>;
  /** Asks the CLIs again when `fresh`; a recent answer is enough otherwise. */
  getPlanLimits(fresh: boolean): Promise<PlanLimits[]>;
  /** Whether the sessions of the CLIs may be read. A no erases what was read. */
  answerCliHistory(allowed: boolean): Promise<void>;
  getUsagePrivacySettings(): Promise<UsagePrivacySettings>;
  updateUsagePrivacySettings(settings: UsagePrivacySettings): Promise<UsagePrivacySettings>;
  getJournalTelemetrySummary(input: JournalTelemetrySummaryInput): Promise<JournalTelemetrySummary>;
}
