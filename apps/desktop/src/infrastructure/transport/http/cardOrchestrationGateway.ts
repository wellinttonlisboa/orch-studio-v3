import type {
  CardOrchestrationGateway,
  StartCardRunInput,
} from "@/application/ports/cardOrchestrationGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  AgentRunEventDto,
  AgentRunSnapshotDto,
  CardArtifactDto,
  CardDto,
  CardReconcileDto,
  CardRolloutDto,
  CardRolloutRecordDto,
  CompleteCardReleaseDto_Serialize,
  PromoteCardToProductionDto_Serialize,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  postJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapAgentRunEvent,
  mapAgentRunSnapshot,
  mapApprovedCard,
  mapCardReconcile,
} from "@/infrastructure/transport/mappers/cardOrchestrationMapper";
import {
  type CardReviewReportDto,
  mapCardReviewReport,
} from "@/infrastructure/transport/mappers/cardReviewMapper";
import {
  mapCardRollout,
  mapCardRolloutRecord,
  mapCompleteRelease,
  mapPromoteRollout,
} from "@/infrastructure/transport/mappers/cardRolloutMapper";

function cardBase(projectId: string, cardId: string, baseUrl: string): string {
  return apiUrl(
    `/api/projects/${encodeURIComponent(projectId)}/board/cards/${encodeURIComponent(cardId)}`,
    baseUrl,
  );
}

export function createHttpCardOrchestrationGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): CardOrchestrationGateway {
  return {
    kind,
    async reconcileCard(projectId, cardId) {
      const dto = await getJson<CardReconcileDto>(
        `${cardBase(projectId, cardId, baseUrl)}/reconcile`,
      );
      return mapCardReconcile(dto);
    },
    async readArtifact(projectId, cardId, relativePath) {
      const url = `${cardBase(projectId, cardId, baseUrl)}/artifacts?path=${encodeURIComponent(relativePath)}`;
      const dto = await getJson<CardArtifactDto>(url);
      return { relativePath: dto.relative_path, content: dto.content };
    },
    async saveArtifact(projectId, cardId, relativePath, content) {
      await putJson(`${cardBase(projectId, cardId, baseUrl)}/artifacts`, {
        relative_path: relativePath,
        content,
      });
    },
    async approveGate(projectId, cardId, gate) {
      const dto = await postJson<CardDto>(`${cardBase(projectId, cardId, baseUrl)}/gates/approve`, {
        gate,
      });
      return mapApprovedCard(dto);
    },
    async startRun(projectId, cardId, input: StartCardRunInput) {
      const dto = await postJson<AgentRunSnapshotDto>(
        `${cardBase(projectId, cardId, baseUrl)}/runs`,
        {
          provider_slug: input.providerSlug,
          phase: input.phase ?? null,
          prompt: input.prompt ?? null,
        },
      );
      return mapAgentRunSnapshot(dto);
    },
    async getLiveRun(projectId, cardId) {
      const dto = await getJson<AgentRunSnapshotDto | null>(
        `${cardBase(projectId, cardId, baseUrl)}/runs`,
      );
      return dto ? mapAgentRunSnapshot(dto) : null;
    },
    async stopRun(projectId, cardId) {
      const dto = await postJson<AgentRunSnapshotDto>(
        `${cardBase(projectId, cardId, baseUrl)}/runs/stop`,
        {},
      );
      return mapAgentRunSnapshot(dto);
    },
    async unstickRun(projectId, cardId) {
      const dto = await postJson<CardDto>(
        `${cardBase(projectId, cardId, baseUrl)}/runs/unstick`,
        {},
      );
      return mapApprovedCard(dto);
    },
    subscribeRunEvents(projectId, cardId, runId, onEvent) {
      const url = apiUrl(
        `/api/projects/${encodeURIComponent(projectId)}/board/cards/${encodeURIComponent(cardId)}/runs/${encodeURIComponent(runId)}/stream`,
        resolveApiBaseUrl(),
      );
      const source = new EventSource(url);
      source.addEventListener("agent_run", (event) => {
        const message = event as MessageEvent<string>;
        if (typeof message.data !== "string") {
          return;
        }
        try {
          const dto = JSON.parse(message.data) as AgentRunEventDto;
          onEvent(mapAgentRunEvent(dto));
        } catch {
          // ignore malformed frames
        }
      });
      return () => {
        source.close();
      };
    },
    async getReviewReport(projectId, cardId) {
      const dto = await getJson<CardReviewReportDto>(
        `${cardBase(projectId, cardId, baseUrl)}/review`,
      );
      return mapCardReviewReport(dto);
    },
    async runReviewChecks(projectId, cardId) {
      const dto = await postJson<CardReviewReportDto>(
        `${cardBase(projectId, cardId, baseUrl)}/review/checks`,
        {},
      );
      return mapCardReviewReport(dto);
    },
    async triggerAutoFix(projectId, cardId, providerSlug) {
      const dto = await postJson<AgentRunSnapshotDto>(
        `${cardBase(projectId, cardId, baseUrl)}/review/auto-fix`,
        { provider_slug: providerSlug },
      );
      return mapAgentRunSnapshot(dto);
    },
    async submitVerdict(projectId, cardId, verdict, notes) {
      const dto = await postJson<CardDto>(
        `${cardBase(projectId, cardId, baseUrl)}/review/verdict`,
        { verdict, notes: notes ?? null },
      );
      return mapApprovedCard(dto);
    },
    async getRollout(projectId, cardId) {
      const dto = await getJson<CardRolloutDto>(`${cardBase(projectId, cardId, baseUrl)}/rollout`);
      return mapCardRollout(dto);
    },
    async recordDeployment(projectId, cardId, input) {
      const dto = await postJson<CardRolloutRecordDto>(
        `${cardBase(projectId, cardId, baseUrl)}/rollout/deployment`,
        {
          environment: input.environment,
          version: input.version,
          feature_flag: input.featureFlag,
          rollout_percentage: input.rolloutPercentage,
          pipeline_url: input.pipelineUrl ?? null,
          status: input.status,
          notes: input.notes,
        },
      );
      return mapCardRolloutRecord(dto);
    },
    async updateRolloutValidation(projectId, cardId, input) {
      const dto = await postJson<CardRolloutRecordDto>(
        `${cardBase(projectId, cardId, baseUrl)}/rollout/validation`,
        {
          validation_id: input.validationId,
          kind: null,
          code: null,
          label: null,
          status: input.status,
          evidence_note: input.evidenceNote,
        },
      );
      return mapCardRolloutRecord(dto);
    },
    async promoteToProduction(projectId, cardId) {
      const dto = await postJson<PromoteCardToProductionDto_Serialize>(
        `${cardBase(projectId, cardId, baseUrl)}/rollout/promote`,
        {},
      );
      return mapPromoteRollout(dto);
    },
    async completeRelease(projectId, cardId, postmortemSummary) {
      const dto = await postJson<CompleteCardReleaseDto_Serialize>(
        `${cardBase(projectId, cardId, baseUrl)}/rollout/complete`,
        { postmortem_summary: postmortemSummary ?? null },
      );
      return mapCompleteRelease(dto);
    },
  };
}
