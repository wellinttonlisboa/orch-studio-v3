import type { TransportKind } from "@/application/ports/systemGateway";
import type { VerificationGateway } from "@/application/ports/verificationGateway";
import type { CardJourneyStep } from "@/domain/board/cardJourneyStep";
import type { UpsertVerificationGateInput } from "@/domain/verification/verificationGate";
import type { VerificationGateDto, VerificationRunDto } from "@/infrastructure/generated/bindings";
import {
  mapVerificationGate,
  mapVerificationRun,
  toUpsertVerificationGateBody,
} from "@/infrastructure/transport/mappers/verificationMapper";
import { apiUrl, deleteJson, getJson, postJson, putJson, resolveApiBaseUrl } from "./client";

function projectPath(projectId: string, baseUrl: string, suffix: string): string {
  return apiUrl(`/api/v3/projects/${encodeURIComponent(projectId)}${suffix}`, baseUrl);
}

function stageQuery(stage?: CardJourneyStep): string {
  return stage ? `?stage=${encodeURIComponent(stage)}` : "";
}

export function createHttpVerificationGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): VerificationGateway {
  return {
    kind,
    async listVerificationGates(projectId, stage) {
      const list = await getJson<VerificationGateDto[]>(
        projectPath(projectId, baseUrl, `/verification-gates${stageQuery(stage)}`),
      );
      return list.map(mapVerificationGate);
    },
    async upsertVerificationGate(input: UpsertVerificationGateInput) {
      const dto = await putJson<VerificationGateDto>(
        projectPath(input.projectId, baseUrl, "/verification-gates"),
        toUpsertVerificationGateBody(input),
      );
      return mapVerificationGate(dto);
    },
    async deleteVerificationGate(projectId, gateId) {
      await deleteJson(
        projectPath(projectId, baseUrl, `/verification-gates/${encodeURIComponent(gateId)}`),
      );
    },
    async runVerificationGate(projectId, cardId, gateId) {
      const dto = await postJson<VerificationRunDto>(
        projectPath(
          projectId,
          baseUrl,
          `/board/cards/${encodeURIComponent(cardId)}/verification-gates/${encodeURIComponent(gateId)}/run`,
        ),
        {},
      );
      return mapVerificationRun(dto);
    },
    async listCardVerificationRuns(projectId, cardId, stage) {
      const list = await getJson<VerificationRunDto[]>(
        projectPath(
          projectId,
          baseUrl,
          `/board/cards/${encodeURIComponent(cardId)}/verification-runs${stageQuery(stage)}`,
        ),
      );
      return list.map(mapVerificationRun);
    },
  };
}
