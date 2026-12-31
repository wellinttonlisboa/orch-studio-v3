import type { CardFollowUpGateway } from "@/application/ports/cardFollowUpGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { CardFollowUp, QueueCardFollowUpInput } from "@/domain/chatIde/cardFollowUp";
import type { CardFollowUpDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  postJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";

function mapFollowUp(dto: CardFollowUpDto): CardFollowUp {
  return {
    id: dto.id,
    content: dto.content,
    providerSlug: dto.provider_slug,
    modelId: dto.model_id ?? null,
    reasoningEffort: dto.reasoning_effort ?? null,
  };
}

function base(projectId: string, cardId: string, baseUrl: string): string {
  return apiUrl(
    `/api/projects/${encodeURIComponent(projectId)}/cards/${encodeURIComponent(cardId)}/follow-ups`,
    baseUrl,
  );
}

/** HTTP adapter for the follow-ups of a card. */
export function createHttpCardFollowUpGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): CardFollowUpGateway {
  return {
    kind,
    async list(projectId, cardId) {
      const rows = await getJson<CardFollowUpDto[]>(base(projectId, cardId, baseUrl));
      return rows.map(mapFollowUp);
    },
    async queue(projectId, cardId, input: QueueCardFollowUpInput) {
      const dto = await postJson<CardFollowUpDto>(base(projectId, cardId, baseUrl), {
        content: input.content,
        provider_slug: input.providerSlug,
        model_id: input.modelId,
        reasoning_effort: input.reasoningEffort,
      });
      return mapFollowUp(dto);
    },
    async rewrite(projectId, cardId, followUpId, content) {
      await putJson(`${base(projectId, cardId, baseUrl)}/${encodeURIComponent(followUpId)}`, {
        content,
      });
    },
    async remove(projectId, cardId, followUpId) {
      await deleteJson(`${base(projectId, cardId, baseUrl)}/${encodeURIComponent(followUpId)}`);
    },
  };
}
