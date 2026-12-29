import type { CopyMergeGateway } from "@/application/ports/copyMergeGateway";
import type {
  AskMergeBody,
  ChooseMergeBody,
  CopyMergeDto,
  MergeWorkDto,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJsonBody,
  getJson,
  postJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import { mapCopyMerge, mapMergeWork } from "@/infrastructure/transport/mappers/copyMergeMapper";

export function createHttpCopyMergeGateway(baseUrl = resolveApiBaseUrl()): CopyMergeGateway {
  const own = (sessionId: string, more = "") =>
    apiUrl(`/api/agent-sessions/${encodeURIComponent(sessionId)}/copy/merge${more}`, baseUrl);
  return {
    async read(sessionId) {
      return mapCopyMerge(await getJson<CopyMergeDto>(own(sessionId)));
    },
    async choose(sessionId, choices) {
      const body: ChooseMergeBody = { choices };
      return mapMergeWork(await putJson<MergeWorkDto>(own(sessionId, "/choices"), body));
    },
    async startOver(sessionId) {
      return mapMergeWork(await deleteJsonBody<MergeWorkDto>(own(sessionId)));
    },
    async ask(sessionId, conflicts) {
      const body: AskMergeBody = { conflicts };
      await postJson(own(sessionId, "/ask"), body);
    },
  };
}
