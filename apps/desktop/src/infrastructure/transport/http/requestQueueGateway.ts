import type { RequestQueueGateway } from "@/application/ports/requestQueueGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { NewAttachment } from "@/domain/agentSession/attachment";
import type {
  DispatchChoice,
  DispatchResult,
  QueuedRequest,
  RequestPermission,
  RequestPreflight,
  RequestQueueStatus,
  RequestWorkType,
} from "@/domain/requestQueue/queuedRequest";
import {
  apiUrl,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";

type AttachmentDto =
  | { type: "image"; name: string; data: string }
  | { type: "text"; name: string; terminal: boolean; text: string }
  | { type: "project_file"; path: string; lines: [number, number] | null }
  | { type: "project_folder"; path: string }
  | { type: "card"; id: string; title: string }
  | { type: "issue"; number: number; title: string }
  | { type: "skill"; slug: string };

type QueuedRequestDto = {
  id: string;
  project_id: string;
  work_type: string;
  provider_slug: string;
  prompt: string;
  model_id: string | null;
  reasoning_effort: string | null;
  permission_ceiling: string;
  attachments: AttachmentDto[];
  status: string;
  failure_code: string | null;
  failure_subject: string | null;
  queued_at_unix_ms: number;
  position: number;
};

type DispatchDto = {
  status: string;
  queued: QueuedRequestDto | null;
  card_id: string | null;
  session_id: string | null;
  run_id: string | null;
};

type PreflightDto = {
  ready: boolean;
  code: string | null;
};

function permissionOf(value: string): RequestPermission {
  if (value === "read_only" || value === "workspace_write") {
    return value;
  }
  return "approval_required";
}

function statusOf(value: string): RequestQueueStatus {
  return value === "failed" ? "failed" : "waiting";
}

function workTypeOf(value: string): RequestWorkType {
  if (value === "chat" || value === "quick_task" || value === "initiative") {
    return value;
  }
  return "card";
}

function mapAttachment(dto: AttachmentDto): NewAttachment {
  switch (dto.type) {
    case "image":
      return { type: "image", name: dto.name, data: dto.data };
    case "text":
      return { type: "text", name: dto.name, terminal: dto.terminal, text: dto.text };
    case "project_file":
      return { type: "file", path: dto.path, lines: dto.lines };
    case "project_folder":
      return { type: "folder", path: dto.path };
    case "card":
      return { type: "card", id: dto.id, title: dto.title };
    case "issue":
      return { type: "issue", number: dto.number, title: dto.title };
    case "skill":
      return { type: "skill", slug: dto.slug };
  }
}

function toAttachment(own: NewAttachment): AttachmentDto {
  switch (own.type) {
    case "image":
      return { type: "image", name: own.name, data: own.data };
    case "text":
      return { type: "text", name: own.name, terminal: own.terminal, text: own.text };
    case "file":
      return { type: "project_file", path: own.path, lines: own.lines };
    case "folder":
      return { type: "project_folder", path: own.path };
    case "card":
      return { type: "card", id: own.id, title: own.title };
    case "issue":
      return { type: "issue", number: own.number, title: own.title };
    case "skill":
      return { type: "skill", slug: own.slug };
  }
}

function mapQueued(dto: QueuedRequestDto): QueuedRequest {
  return {
    id: dto.id,
    projectId: dto.project_id,
    workType: workTypeOf(dto.work_type),
    providerSlug: dto.provider_slug,
    prompt: dto.prompt,
    modelId: dto.model_id,
    reasoningEffort: dto.reasoning_effort,
    permissionCeiling: permissionOf(dto.permission_ceiling),
    attachments: (dto.attachments ?? []).map(mapAttachment),
    status: statusOf(dto.status),
    failureCode: dto.failure_code,
    failureSubject: dto.failure_subject,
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
    runId: dto.run_id,
  };
}

function choiceBody(choice: DispatchChoice) {
  return {
    model_id: choice.modelId,
    reasoning_effort: choice.reasoningEffort,
    permission_ceiling: choice.permissionCeiling,
    attachments: choice.attachments.map(toAttachment),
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
    async dispatch(projectId, workType, providerSlug, prompt, choice) {
      const url = apiUrl(`/api/projects/${encodeURIComponent(projectId)}/requests`, baseUrl);
      return mapDispatch(
        await postJson<DispatchDto>(url, {
          work_type: workType,
          provider_slug: providerSlug,
          prompt,
          ...choiceBody(choice),
        }),
      );
    },
    async preflight(projectId, workType) {
      const url = apiUrl(
        `/api/projects/${encodeURIComponent(projectId)}/requests/preflight?work_type=${encodeURIComponent(workType)}`,
        baseUrl,
      );
      const dto = await getJson<PreflightDto>(url);
      return { ready: dto.ready, code: dto.code } satisfies RequestPreflight;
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
