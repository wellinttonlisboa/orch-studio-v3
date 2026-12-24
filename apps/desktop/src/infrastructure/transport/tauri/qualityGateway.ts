import type { QualityGateway } from "@/application/ports/qualityGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import {
  mapCardQualitySummary,
  mapProjectQualitySummary,
  mapSessionMetric,
} from "@/infrastructure/transport/mappers/qualityMapper";

export function createTauriQualityGateway(kind: TransportKind): QualityGateway {
  return {
    kind,
    async getProjectSummary(projectId) {
      const dto = await commands.getProjectQualitySummary(projectId);
      return mapProjectQualitySummary(dto);
    },
    async listSessionMetrics(projectId) {
      const dtos = await commands.listSessionMetrics(projectId);
      return dtos.map(mapSessionMetric);
    },
    async getCardSummary(projectId, cardId) {
      const dto = await commands.getCardQualitySummary(projectId, cardId);
      return mapCardQualitySummary(dto);
    },
    async getGlobalSummary() {
      const dto = await commands.getGlobalQualitySummary();
      return mapProjectQualitySummary(dto);
    },
    async listGlobalSessionMetrics() {
      const dtos = await commands.listGlobalSessionMetrics();
      return dtos.map(mapSessionMetric);
    },
  };
}
