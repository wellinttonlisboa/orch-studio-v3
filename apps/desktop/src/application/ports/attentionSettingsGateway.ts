import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  AttentionSettings,
  UpdateAttentionSettingsInput,
} from "@/domain/settings/attentionSettings";

export type AttentionSettingsGateway = {
  readonly kind: TransportKind;
  getAttentionSettings(): Promise<AttentionSettings>;
  updateAttentionSettings(input: UpdateAttentionSettingsInput): Promise<AttentionSettings>;
};
