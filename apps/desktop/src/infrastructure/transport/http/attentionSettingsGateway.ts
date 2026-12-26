import type { AttentionSettingsGateway } from "@/application/ports/attentionSettingsGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { UpdateAttentionSettingsInput } from "@/domain/settings/attentionSettings";
import type { AttentionShortcutSettingsDto } from "@/infrastructure/generated/bindings";
import {
  mapAttentionSettings,
  toUpdateAttentionSettingsBody,
} from "@/infrastructure/transport/mappers/attentionSettingsMapper";
import { apiUrl, getJson, putJson, resolveApiBaseUrl } from "./client";

export function createHttpAttentionSettingsGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): AttentionSettingsGateway {
  const path = apiUrl("/api/v3/settings/attention-shortcuts", baseUrl);
  return {
    kind,
    async getAttentionSettings() {
      const dto = await getJson<AttentionShortcutSettingsDto>(path);
      return mapAttentionSettings(dto);
    },
    async updateAttentionSettings(input: UpdateAttentionSettingsInput) {
      const dto = await putJson<AttentionShortcutSettingsDto>(
        path,
        toUpdateAttentionSettingsBody(input),
      );
      return mapAttentionSettings(dto);
    },
  };
}
