import type { ProjectGateway } from "@/application/ports/projectGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import { mapProject } from "@/infrastructure/transport/mappers";

export function createTauriProjectGateway(kind: TransportKind): ProjectGateway {
  return {
    kind,
    async listProjects() {
      const projects = await commands.listProjects();
      return projects.map(mapProject);
    },
  };
}
