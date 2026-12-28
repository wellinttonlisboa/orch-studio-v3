import type { TransportKind } from "@/application/ports/systemGateway";
import type { UsageGateway } from "@/application/ports/usageGateway";
import type {
  AnswerCliHistoryBody,
  JournalTelemetrySummaryDto,
  PlanLimitsDto,
  UsagePrivacySettingsDto,
  UsageReportDto,
} from "@/infrastructure/generated/bindings";
import {
  mapJournalTelemetrySummary,
  mapPlanLimits,
  mapUsagePrivacySettings,
  mapUsageReport,
  toUsagePrivacySettingsBody,
} from "@/infrastructure/transport/mappers/usageMapper";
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

export function createHttpUsageGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): UsageGateway {
  return {
    kind,
    async getReport({ period, projectId, providers }, fresh) {
      const query = queryParams({
        period,
        project_id: projectId ?? undefined,
        providers: providers?.join(","),
        fresh: fresh ? "true" : undefined,
      });
      return mapUsageReport(await getJson<UsageReportDto>(apiUrl(`/api/usage${query}`, baseUrl)));
    },
    async getPlanLimits(fresh) {
      const query = queryParams({ fresh: fresh ? "true" : undefined });
      const dto = await getJson<PlanLimitsDto[]>(apiUrl(`/api/usage/limits${query}`, baseUrl));
      return dto.map(mapPlanLimits);
    },
    async answerCliHistory(allowed) {
      const body: AnswerCliHistoryBody = { allowed };
      await putJson(apiUrl("/api/usage/history", baseUrl), body);
    },
    async getUsagePrivacySettings() {
      const dto = await getJson<UsagePrivacySettingsDto>(apiUrl("/api/usage/privacy", baseUrl));
      return mapUsagePrivacySettings(dto);
    },
    async updateUsagePrivacySettings(settings) {
      const dto = await putJson<UsagePrivacySettingsDto>(
        apiUrl("/api/usage/privacy", baseUrl),
        toUsagePrivacySettingsBody(settings),
      );
      return mapUsagePrivacySettings(dto);
    },
    async getJournalTelemetrySummary(input) {
      const dto = await getJson<JournalTelemetrySummaryDto>(
        apiUrl(
          `/api/usage/journal-telemetry${queryParams({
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
