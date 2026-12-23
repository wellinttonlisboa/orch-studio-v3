import type { GitGateway } from "@/application/ports/gitGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import { mapGitStatus } from "@/infrastructure/transport/mappers/gitMapper";

export function createTauriGitGateway(kind: TransportKind): GitGateway {
  return {
    kind,
    async getStatus(projectId) {
      const dto = await commands.getProjectGitStatus(projectId);
      return mapGitStatus(dto);
    },
    async stage(projectId, paths) {
      await commands.stageFiles(projectId, paths);
    },
    async unstage(projectId, paths) {
      await commands.unstageFiles(projectId, paths);
    },
    async commit(projectId, message) {
      await commands.commitChanges(projectId, message);
    },
  };
}
