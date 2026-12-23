import type { RagGateway } from "@/application/ports/ragGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import {
  mapRagConfig,
  mapRagIndexStatus,
  mapRagSearchHit,
  mapRagStatus,
  mapStandaloneRagResult,
  toUpdateRagConfigInput,
} from "@/infrastructure/transport/mappers/ragMapper";

export function createTauriRagGateway(kind: TransportKind): RagGateway {
  return {
    kind,
    async getRagStatus(projectId) {
      const dto = await commands.getRagStatus(projectId);
      return mapRagStatus(dto);
    },
    async updateRagConfig(projectId, config) {
      const dto = await commands.updateRagConfig(projectId, toUpdateRagConfigInput(config));
      return mapRagConfig(dto);
    },
    async reindexProjectRag(projectId) {
      const dto = await commands.reindexProjectRag(projectId);
      return mapRagIndexStatus(dto);
    },
    async searchProjectRag(projectId, query, limit) {
      const hits = await commands.searchProjectRag(projectId, query, limit);
      return hits.map(mapRagSearchHit);
    },
    async createStandaloneRagProject(input) {
      const dto = await commands.createStandaloneRagProject({
        parent_path: input.parentPath,
        folder_name: input.folderName,
        display_name: input.displayName ?? null,
        init_git: input.initGit,
      });
      return mapStandaloneRagResult(dto);
    },
  };
}
