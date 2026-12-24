import type { NotificationsGateway } from "@/application/ports/notificationsGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { AttentionItemDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import { mapAttentionItem } from "@/infrastructure/transport/mappers/notificationsMapper";

type AckAttentionResponse = {
  item_id: string;
  acknowledged_at_unix_ms: number;
};

export function createHttpNotificationsGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): NotificationsGateway {
  return {
    kind,
    async listAttentionFeed() {
      const dto = await getJson<AttentionItemDto[]>(
        apiUrl("/api/notifications/attention", baseUrl),
      );
      return dto.map(mapAttentionItem);
    },
    async listProjectAttentionItems(projectId) {
      const dto = await getJson<AttentionItemDto[]>(
        apiUrl(`/api/projects/${encodeURIComponent(projectId)}/attention`, baseUrl),
      );
      return dto.map(mapAttentionItem);
    },
    async acknowledgeAttentionItem(itemId) {
      const dto = await postJson<AckAttentionResponse>(
        apiUrl(`/api/notifications/attention/${encodeURIComponent(itemId)}/ack`, baseUrl),
        {},
      );
      return dto.acknowledged_at_unix_ms;
    },
  };
}
