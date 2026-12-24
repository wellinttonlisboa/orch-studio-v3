import type { TransportKind } from "@/application/ports/systemGateway";
import type { AttentionItem } from "@/domain/notifications/attentionItem";

/** Port for the cross-project attention feed. */
export interface NotificationsGateway {
  readonly kind: TransportKind;
  listAttentionFeed(): Promise<AttentionItem[]>;
  listProjectAttentionItems(projectId: string): Promise<AttentionItem[]>;
  acknowledgeAttentionItem(itemId: string): Promise<number>;
}
