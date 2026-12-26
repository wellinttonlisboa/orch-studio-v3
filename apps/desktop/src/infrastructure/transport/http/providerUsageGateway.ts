import type { ProviderUsageGateway } from "@/application/ports/providerUsageGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  JournalTelemetrySummaryDto,
  ProviderUsageOverviewDto,
  UsagePrivacySettingsDto,
} from "@/infrastructure/generated/bindings";
import {
  mapJournalTelemetrySummary,
  mapProviderUsageOverview,
  mapUsagePrivacySettings,
  toUsagePrivacySettingsBody,
} from "@/infrastructure/transport/mappers/providerUsageMapper";
import { apiUrl, getJson, putJson, resolveApiBaseUrl } from "./client";

function queryParams(entries: Record<string, string | undefined>): string {
  const params = new URLSearchParams();
  for (const [key, value] of Object.entries(entries)) {
    if (value) {
      params.set(key, value);
    }
  }
  const query = params.toString();
  return query ? `?${query}` : "";
}

export function createHttpProviderUsageGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): ProviderUsageGateway {
  return {
    kind,
    async getUsagePrivacySettings() {
      const dto = await getJson<UsagePrivacySettingsDto>(apiUrl("/api/v3/usage/privacy", baseUrl));
      return mapUsagePrivacySettings(dto);
    },
    async updateUsagePrivacySettings(settings) {
      const dto = await putJson<UsagePrivacySettingsDto>(
        apiUrl("/api/v3/usage/privacy", baseUrl),
        toUsagePrivacySettingsBody(settings),
      );
      return mapUsagePrivacySettings(dto);
    },
    async getProviderUsageOverview(input) {
      const dto = await getJson<ProviderUsageOverviewDto>(
        apiUrl(
          `/api/v3/usage/overview${queryParams({
            window: input.window,
            project_id: input.projectId ?? undefined,
          })}`,
          baseUrl,
        ),
      );
      return mapProviderUsageOverview(dto);
    },
    async getJournalTelemetrySummary(input) {
      const dto = await getJson<JournalTelemetrySummaryDto>(
        apiUrl(
          `/api/v3/usage/journal-telemetry${queryParams({
            window: input.window,
            project_id: input.projectId ?? undefined,
            agent_profile_id: input.agentProfileId ?? undefined,
            stage: input.stage ?? undefined,
          })}`,
          baseUrl,
        ),
      );
      return mapJournalTelemetrySummary(dto);
    },
  };
}
