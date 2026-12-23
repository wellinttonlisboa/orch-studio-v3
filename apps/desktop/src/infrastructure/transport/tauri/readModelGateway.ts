import type { ReadModelGateway } from "@/application/ports/readModelGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import {
  mapReadModelStatus,
  mapWorkspaceSearchHit,
} from "@/infrastructure/transport/mappers/readModelMapper";

export function createTauriReadModelGateway(kind: TransportKind): ReadModelGateway {
  return {
    kind,
    async getStatus() {
      const dto = await commands.getReadModelStatus();
      return mapReadModelStatus(dto);
    },
    async rebuild(projectId) {
      const dto = await commands.rebuildReadModel(projectId ?? null);
      return mapReadModelStatus(dto);
    },
    async searchWorkspace({ query, projectId, limit }) {
      const dto = await commands.searchWorkspace(query, projectId ?? null, limit ?? null);
      return dto.map(mapWorkspaceSearchHit);
    },
  };
}
