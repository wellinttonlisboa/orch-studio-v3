import type { ProjectFilesGateway } from "@/application/ports/projectFilesGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import {
  mapProjectFileEntry,
  mapProjectFilePreview,
} from "@/infrastructure/transport/mappers/projectFilesMapper";

export function createTauriProjectFilesGateway(kind: TransportKind): ProjectFilesGateway {
  return {
    kind,
    async listProjectFiles(projectId, options = {}) {
      const dto = await commands.listProjectFiles(
        projectId,
        options.rootRelative ?? null,
        options.search ?? null,
      );
      return dto.map(mapProjectFileEntry);
    },
    async readProjectFile(projectId, relativePath) {
      const dto = await commands.readProjectFile(projectId, relativePath);
      return mapProjectFilePreview(dto);
    },
  };
}
