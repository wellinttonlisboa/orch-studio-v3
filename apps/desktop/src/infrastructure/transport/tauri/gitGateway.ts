import type { GitGateway } from "@/application/ports/gitGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import { mapGitStatus } from "@/infrastructure/transport/mappers/gitMapper";

export function createTauriGitGateway(kind: TransportKind): GitGateway {
  return {
    kind,
    async getStatus(projectId) {
      const dto = await commands.getProjectGitStatus({ project_id: projectId });
      return mapGitStatus(dto);
    },
    async stage(projectId, paths) {
      await commands.stageFiles({ project_id: projectId, paths });
    },
    async unstage(projectId, paths) {
      await commands.unstageFiles({ project_id: projectId, paths });
    },
    async commit(projectId, message) {
      await commands.commitChanges({ project_id: projectId, message });
    },
  };
}
