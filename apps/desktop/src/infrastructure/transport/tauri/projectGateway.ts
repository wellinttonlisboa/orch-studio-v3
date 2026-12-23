import type { ProjectGateway } from "@/application/ports/projectGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import {
  mapProjectAnalysis,
  mapProjectInitResult,
} from "@/infrastructure/transport/mappers/doctorMapper";
import { mapProject } from "@/infrastructure/transport/mappers/projectMapper";

export function createTauriProjectGateway(kind: TransportKind): ProjectGateway {
  return {
    kind,
    async listProjects() {
      const projects = await commands.listProjects();
      return projects.map(mapProject);
    },
    async registerProject(path, displayName) {
      const dto = await commands.registerProject(path, displayName ?? null, null);
      return mapProject(dto);
    },
    async removeProject(id) {
      await commands.removeProject(id);
    },
    async pickProjectDirectory() {
      return commands.pickProjectDirectory();
    },
    async analyzeProject(path) {
      const dto = await commands.analyzeProject(path);
      return mapProjectAnalysis(dto);
    },
    async initializeProject(path, options) {
      const dto = await commands.initializeProject(
        path,
        options?.displayName ?? null,
        options?.initGit ?? false,
      );
      return mapProjectInitResult(dto);
    },
  };
}
