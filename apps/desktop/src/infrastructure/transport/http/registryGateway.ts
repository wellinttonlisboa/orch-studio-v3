import type { RegistryGateway } from "@/application/ports/registryGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  RegistryDto,
  RegistryOverviewDto,
  SyncPreviewDto,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapRegistry,
  mapRegistryOverview,
} from "@/infrastructure/transport/mappers/registryOverviewMapper";
import { mapSyncPreview } from "@/infrastructure/transport/mappers/syncPreviewMapper";

function projectPath(projectId: string, suffix: string, baseUrl: string) {
  return apiUrl(`/api/projects/${encodeURIComponent(projectId)}/registry${suffix}`, baseUrl);
}

export function createHttpRegistryGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): RegistryGateway {
  return {
    kind,
    async listRegistries() {
      const dto = await getJson<RegistryDto[]>(apiUrl("/api/registry", baseUrl));
      return dto.map(mapRegistry);
    },
    async addRegistry(input) {
      const dto = await postJson<RegistryDto>(apiUrl("/api/registry", baseUrl), {
        name: input.name ?? "",
        url: input.url,
        git_ref: input.gitRef,
        layer: input.layer,
        project_id: input.projectId ?? "",
      });
      return mapRegistry(dto);
    },
    async removeRegistry(id) {
      await deleteJson(apiUrl(`/api/registry/${encodeURIComponent(id)}`, baseUrl));
    },
    async overview(projectId) {
      return mapRegistryOverview(
        await getJson<RegistryOverviewDto>(projectPath(projectId, "", baseUrl)),
      );
    },
    async previewSync(projectId) {
      return mapSyncPreview(
        await postJson<SyncPreviewDto>(projectPath(projectId, "/sync/preview", baseUrl), {}),
      );
    },
    async applySync(projectId, input) {
      return mapRegistryOverview(
        await postJson<RegistryOverviewDto>(projectPath(projectId, "/sync/apply", baseUrl), {
          keep_pinned: input.keepPinned,
          approve_executables: input.approveExecutables,
        }),
      );
    },
    async pinItem(projectId, kind, slug) {
      return mapRegistryOverview(
        await postJson<RegistryOverviewDto>(projectPath(projectId, "/pin", baseUrl), {
          kind,
          slug,
        }),
      );
    },
    async overrideItem(projectId, kind, slug, body) {
      return mapRegistryOverview(
        await postJson<RegistryOverviewDto>(projectPath(projectId, "/override", baseUrl), {
          kind,
          slug,
          body: body ?? null,
        }),
      );
    },
    async trustExecutables(projectId, hashes) {
      await postJson(projectPath(projectId, "/trust", baseUrl), { hashes });
    },
    async materialize(projectId) {
      return mapRegistryOverview(
        await postJson<RegistryOverviewDto>(projectPath(projectId, "/materialize", baseUrl), {}),
      );
    },
  };
}
