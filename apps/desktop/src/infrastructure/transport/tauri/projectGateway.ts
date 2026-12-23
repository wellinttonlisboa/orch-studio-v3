import type { ProjectGateway } from "@/application/ports/projectGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import { mapProject } from "@/infrastructure/transport/mappers/projectMapper";

export function createTauriProjectGateway(kind: TransportKind): ProjectGateway {
  return {
    kind,
    async listProjects() {
      const projects = await commands.listProjects();
      return projects.map(mapProject);
    },
    async registerProject(path, displayName) {
      const dto = await commands.registerProject({
        path,
        display_name: displayName ?? null,
      });
      return mapProject(dto);
    },
    async removeProject(id) {
      await commands.removeProject({ project_id: id });
    },
    async pickProjectDirectory() {
      return commands.pickProjectDirectory();
    },
  };
}
