import type { MessageQueueGateway } from "@/application/ports/messageQueueGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import {
  apiUrl,
  deleteJson,
  postJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import { toAttachmentBody } from "@/infrastructure/transport/mappers/attachmentMapper";

export function createHttpMessageQueueGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): MessageQueueGateway {
  return {
    kind,
    async change(projectId, sessionId, change) {
      const [project, session] = [projectId, sessionId].map(encodeURIComponent);
      const queue = apiUrl(`/api/projects/${project}/agent-sessions/${session}/queue`, baseUrl);
      const one = (id: string) => `${queue}/${encodeURIComponent(id)}`;
      switch (change.type) {
        case "add":
          await postJson(queue, {
            content: change.message.content,
            attachments: change.message.attachments.map(toAttachmentBody),
            provider_slug: change.message.providerSlug,
            permission_ceiling: change.message.permission,
          });
          return;
        case "rewrite":
          return putJson(one(change.id), { content: change.content });
        case "remove":
          return deleteJson(one(change.id));
        case "reorder":
          return putJson(queue, { ids: change.ids });
        case "send":
          await postJson(`${one(change.id)}/send`, {});
      }
    },
  };
}
