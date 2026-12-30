import type { InitiativeGateway } from "@/application/ports/initiativeGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { InitiativeDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import { mapInitiative } from "@/infrastructure/transport/mappers/initiativeMapper";

function path(id: string, suffix: string, baseUrl: string) {
  return apiUrl(`/api/initiatives/${encodeURIComponent(id)}${suffix}`, baseUrl);
}

export function createHttpInitiativeGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): InitiativeGateway {
  return {
    kind,
    async listInitiatives() {
      const dto = await getJson<InitiativeDto[]>(apiUrl("/api/initiatives", baseUrl));
      return dto.map(mapInitiative);
    },
    async createInitiative(input) {
      const dto = await postJson<InitiativeDto>(apiUrl("/api/initiatives", baseUrl), {
        title: input.title ?? "",
        workspace_id: input.workspaceId,
        project_ids: input.projectIds,
        prompt: input.prompt,
        provider_slug: input.providerSlug,
      });
      return mapInitiative(dto);
    },
    async showInitiative(id) {
      return mapInitiative(await getJson<InitiativeDto>(path(id, "", baseUrl)));
    },
    async approveContract(id) {
      return mapInitiative(
        await postJson<InitiativeDto>(path(id, "/approve-contract", baseUrl), {}),
      );
    },
    async requestChanges(id, feedback) {
      return mapInitiative(
        await postJson<InitiativeDto>(path(id, "/request-changes", baseUrl), { feedback }),
      );
    },
    async stopInitiative(id) {
      return mapInitiative(await postJson<InitiativeDto>(path(id, "/stop", baseUrl), {}));
    },
    async cancelInitiative(id, confirmed) {
      return mapInitiative(
        await postJson<InitiativeDto>(path(id, "/cancel", baseUrl), { confirmed }),
      );
    },
    async reviewChangeset(id) {
      return mapInitiative(
        await postJson<InitiativeDto>(path(id, "/review-changeset", baseUrl), {}),
      );
    },
  };
}
