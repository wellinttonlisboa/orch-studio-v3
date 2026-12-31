import type {
  CardOrchestrationGateway,
  StartCardRunInput,
} from "@/application/ports/cardOrchestrationGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  AgentRunSnapshotDto,
  AgentRunSummaryDto,
  CardArtifactDto,
  CardChecksDto,
  CardDto,
  CardReconcileDto,
  CardReviewReportDto,
  CardRolloutDto,
  CardRolloutRecordDto,
  CompleteCardReleaseDto,
  PromoteCardToProductionDto,
  TaskPromptDto,
  TickChecklistItemBody,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  postJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapAgentRunSnapshot,
  mapAgentRunSummary,
} from "@/infrastructure/transport/mappers/agentRunMapper";
import { mapCardChecks } from "@/infrastructure/transport/mappers/cardChecksMapper";
import {
  mapApprovedCard,
  mapCardReconcile,
} from "@/infrastructure/transport/mappers/cardOrchestrationMapper";
import { mapCardReviewReport } from "@/infrastructure/transport/mappers/cardReviewMapper";
import {
  mapCardRollout,
  mapCardRolloutRecord,
  mapCompleteRelease,
  mapPromoteRollout,
} from "@/infrastructure/transport/mappers/cardRolloutMapper";
import { mapTaskPrompt } from "@/infrastructure/transport/mappers/taskPromptMapper";

function cardBase(projectId: string, cardId: string, baseUrl: string): string {
  return apiUrl(
    `/api/projects/${encodeURIComponent(projectId)}/cards/${encodeURIComponent(cardId)}`,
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
          profile_slug: input.profileSlug ?? null,
          provider_slug: input.providerSlug ?? null,
          stage: input.stage ?? null,
          check: input.check ?? null,
          prompt: input.prompt ?? null,
          each_task: input.eachTask ?? false,
          model_id: input.modelId ?? null,
          reasoning_effort: input.reasoningEffort ?? null,
          permission_ceiling: input.permissionCeiling ?? null,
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
    async listRuns(projectId, cardId) {
      const url = `${cardBase(projectId, cardId, baseUrl)}/runs/history`;
      return (await getJson<AgentRunSummaryDto[]>(url)).map(mapAgentRunSummary);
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
    async triggerAutoFix(projectId, cardId, findingIds) {
      const dto = await postJson<AgentRunSnapshotDto>(
        `${cardBase(projectId, cardId, baseUrl)}/review/auto-fix`,
        { finding_ids: findingIds },
      );
      return mapAgentRunSnapshot(dto);
    },
    async dismissFinding(projectId, cardId, findingId, reason) {
      const finding = `review/findings/${encodeURIComponent(findingId)}/dismissal`;
      await putJson(`${cardBase(projectId, cardId, baseUrl)}/${finding}`, { reason });
    },
    async getChecks(projectId, cardId) {
      const url = `${cardBase(projectId, cardId, baseUrl)}/checks`;
      return mapCardChecks(await getJson<CardChecksDto>(url));
    },
    async tickChecklistItem(projectId, cardId, itemId, checked) {
      const item = `checks/checklist/${encodeURIComponent(itemId)}`;
      const body: TickChecklistItemBody = { checked };
      await putJson(`${cardBase(projectId, cardId, baseUrl)}/${item}`, body);
    },
    async listTaskPrompts(projectId, cardId) {
      const url = `${cardBase(projectId, cardId, baseUrl)}/tasks`;
      return (await getJson<TaskPromptDto[]>(url)).map(mapTaskPrompt);
    },
    async saveTaskGuidance(projectId, cardId, taskId, text) {
      const task = `tasks/${encodeURIComponent(taskId)}/guidance`;
      await putJson(`${cardBase(projectId, cardId, baseUrl)}/${task}`, { text });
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
      const dto = await postJson<PromoteCardToProductionDto>(
        `${cardBase(projectId, cardId, baseUrl)}/rollout/promote`,
        {},
      );
      return mapPromoteRollout(dto);
    },
    async completeRelease(projectId, cardId, postmortemSummary) {
      const dto = await postJson<CompleteCardReleaseDto>(
        `${cardBase(projectId, cardId, baseUrl)}/rollout/complete`,
        { postmortem_summary: postmortemSummary ?? null },
      );
      return mapCompleteRelease(dto);
    },
  };
}
