import type { NotificationsGateway } from "@/application/ports/notificationsGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import { mapAttentionItem } from "@/infrastructure/transport/mappers/notificationsMapper";

export function createTauriNotificationsGateway(kind: TransportKind): NotificationsGateway {
  return {
    kind,
    async listAttentionFeed() {
      const dto = await commands.listAttentionFeed();
      return dto.map(mapAttentionItem);
    },
    async listProjectAttentionItems(projectId) {
      const dto = await commands.listProjectAttentionItems(projectId);
      return dto.map(mapAttentionItem);
    },
    async acknowledgeAttentionItem(itemId) {
      return commands.acknowledgeAttentionItem(itemId);
    },
  };
}
