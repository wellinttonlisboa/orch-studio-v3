import type { QualityGateway } from "@/application/ports/qualityGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  CardQualitySummaryDto,
  ProjectQualitySummaryDto,
  SessionMetricDto,
} from "@/infrastructure/generated/bindings";
import { apiUrl, getJson, resolveApiBaseUrl } from "@/infrastructure/transport/http/client";
import {
  mapCardQualitySummary,
  mapProjectQualitySummary,
  mapSessionMetric,
} from "@/infrastructure/transport/mappers/qualityMapper";

export function createHttpQualityGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): QualityGateway {
  const projectBase = (projectId: string) =>
    apiUrl(`/api/projects/${encodeURIComponent(projectId)}`, baseUrl);

  return {
    kind,
    async getProjectSummary(projectId) {
      const dto = await getJson<ProjectQualitySummaryDto>(
        `${projectBase(projectId)}/quality/summary`,
      );
      return mapProjectQualitySummary(dto);
    },
    async listSessionMetrics(projectId) {
      const dtos = await getJson<SessionMetricDto[]>(`${projectBase(projectId)}/quality/metrics`);
      return dtos.map(mapSessionMetric);
    },
    async getCardSummary(projectId, cardId) {
      const dto = await getJson<CardQualitySummaryDto>(
        `${projectBase(projectId)}/cards/${encodeURIComponent(cardId)}/quality`,
      );
      return mapCardQualitySummary(dto);
    },
    async getGlobalSummary() {
      const dto = await getJson<ProjectQualitySummaryDto>(
        apiUrl("/api/global/quality/summary", baseUrl),
      );
      return mapProjectQualitySummary(dto);
    },
    async listGlobalSessionMetrics() {
      const dtos = await getJson<SessionMetricDto[]>(
        apiUrl("/api/global/quality/metrics", baseUrl),
      );
      return dtos.map(mapSessionMetric);
    },
  };
}
