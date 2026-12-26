import type { SpecKitGateway } from "@/application/ports/specKitGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { SpecArtifactBody } from "@/domain/specKit/specKit";
import type {
  SpecAnalyzeReportDto,
  SpecArtifactBodyDto,
  SpecArtifactEntryDto,
  ToggleSpecTaskResponseDto,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  postJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapSpecAnalyzeReport,
  mapSpecArtifactBody,
  mapSpecArtifactEntry,
  mapToggleSpecTaskResult,
  toSpecArtifactBodyDto,
} from "@/infrastructure/transport/mappers/specKitMapper";

function specsBase(projectId: string, cardId: string, baseUrl: string): string {
  return apiUrl(
    `/api/v3/projects/${encodeURIComponent(projectId)}/cards/${encodeURIComponent(cardId)}/specs`,
    baseUrl,
  );
}

export function createHttpSpecKitGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): SpecKitGateway {
  return {
    kind,
    async listArtifacts(projectId, cardId) {
      const dto = await getJson<SpecArtifactEntryDto[]>(specsBase(projectId, cardId, baseUrl));
      return dto.map(mapSpecArtifactEntry);
    },
    async readArtifact(projectId, cardId, relativePath) {
      const url = `${specsBase(projectId, cardId, baseUrl)}/artifact?path=${encodeURIComponent(relativePath)}`;
      const dto = await getJson<SpecArtifactBodyDto>(url);
      return mapSpecArtifactBody(dto);
    },
    async writeArtifact(projectId, cardId, body: SpecArtifactBody) {
      await putJson(
        `${specsBase(projectId, cardId, baseUrl)}/artifact`,
        toSpecArtifactBodyDto(body),
      );
    },
    async toggleTask(projectId, cardId, lineIndex) {
      const dto = await postJson<ToggleSpecTaskResponseDto>(
        `${specsBase(projectId, cardId, baseUrl)}/tasks/toggle`,
        { line_index: lineIndex },
      );
      return mapToggleSpecTaskResult(dto);
    },
    async analyzeSpecs(projectId, cardId) {
      const dto = await postJson<SpecAnalyzeReportDto>(
        `${specsBase(projectId, cardId, baseUrl)}/analyze`,
        {},
      );
      return mapSpecAnalyzeReport(dto);
    },
  };
}
