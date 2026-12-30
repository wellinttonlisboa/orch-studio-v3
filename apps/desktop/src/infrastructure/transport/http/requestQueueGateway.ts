import type { RequestQueueGateway } from "@/application/ports/requestQueueGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { DispatchResult, QueuedRequest } from "@/domain/requestQueue/queuedRequest";
import {
  apiUrl,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";

type QueuedRequestDto = {
  id: string;
  project_id: string;
  work_type: string;
  provider_slug: string;
  prompt: string;
  queued_at_unix_ms: number;
  position: number;
};

type DispatchDto = {
  status: string;
  queued: QueuedRequestDto | null;
  card_id: string | null;
  session_id: string | null;
};

function mapQueued(dto: QueuedRequestDto): QueuedRequest {
  return {
    id: dto.id,
    projectId: dto.project_id,
    workType: dto.work_type as QueuedRequest["workType"],
    providerSlug: dto.provider_slug,
    prompt: dto.prompt,
    queuedAtUnixMs: dto.queued_at_unix_ms,
    position: dto.position,
  };
}

function mapDispatch(dto: DispatchDto): DispatchResult {
  return {
    status: dto.status === "queued" ? "queued" : "started",
    queued: dto.queued ? mapQueued(dto.queued) : null,
    cardId: dto.card_id,
    sessionId: dto.session_id,
  };
}

export function createHttpRequestQueueGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): RequestQueueGateway {
  return {
    kind,
    async listQueued() {
      return (await getJson<QueuedRequestDto[]>(apiUrl("/api/request-queue", baseUrl))).map(
        mapQueued,
      );
    },
    async dispatch(projectId, workType, providerSlug, prompt) {
      const url = apiUrl(`/api/projects/${encodeURIComponent(projectId)}/requests`, baseUrl);
      return mapDispatch(
        await postJson<DispatchDto>(url, {
          work_type: workType,
          provider_slug: providerSlug,
          prompt,
        }),
      );
    },
    async runNow(id) {
      const url = apiUrl(`/api/request-queue/${encodeURIComponent(id)}/run-now`, baseUrl);
      return mapDispatch(await postJson<DispatchDto>(url, {}));
    },
    async cancel(id) {
      await postJson(apiUrl(`/api/request-queue/${encodeURIComponent(id)}/cancel`, baseUrl), {});
    },
  };
}
