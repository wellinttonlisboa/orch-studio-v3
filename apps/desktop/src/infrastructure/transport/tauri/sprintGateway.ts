import type { SprintGateway } from "@/application/ports/sprintGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { SprintScope } from "@/domain/sprints/sprintScope";
import { commands } from "@/infrastructure/generated/bindings";
import { createHttpSprintGateway } from "@/infrastructure/transport/http/sprintGateway";
import { mapSprint, mapSprintReport } from "@/infrastructure/transport/mappers/sprintMapper";

function ensureProjectId(scope: SprintScope, projectId: string | null): string {
  if (scope !== "project" || !projectId) {
    throw new Error("Project id required for project-scoped sprint IPC");
  }
  return projectId;
}

/** Global sprint operations fall back to the local HTTP API when IPC has no global commands. */
export function createTauriSprintGateway(kind: TransportKind): SprintGateway {
  const httpGlobal = createHttpSprintGateway(kind);

  return {
    kind,
    async listSprints(scope, projectId) {
      if (scope === "global") {
        return httpGlobal.listSprints(scope, undefined);
      }
      const id = ensureProjectId(scope, projectId ?? null);
      const dtos = await commands.listProjectSprints(id);
      return dtos.map(mapSprint);
    },
    async createSprint(scope, projectId, input) {
      if (scope === "global") {
        return httpGlobal.createSprint(scope, null, input);
      }
      const id = ensureProjectId(scope, projectId);
      const dto = await commands.createProjectSprint(
        id,
        input.name,
        input.goal,
        input.startDateUnixMs,
        input.endDateUnixMs,
      );
      return mapSprint(dto);
    },
    async updateSprint(scope, projectId, sprintId, input) {
      if (scope === "global") {
        await httpGlobal.updateSprint(scope, null, sprintId, input);
        return;
      }
      const id = ensureProjectId(scope, projectId);
      await commands.updateProjectSprint(
        id,
        sprintId,
        input.name,
        input.goal,
        input.startDateUnixMs,
        input.endDateUnixMs,
        input.status ?? null,
      );
    },
    async deleteSprint(scope, projectId, sprintId) {
      if (scope === "global") {
        await httpGlobal.deleteSprint(scope, null, sprintId);
        return;
      }
      const id = ensureProjectId(scope, projectId);
      await commands.deleteProjectSprint(id, sprintId);
    },
    async getSprintReport(scope, projectId, sprintId) {
      if (scope === "global") {
        return httpGlobal.getSprintReport(scope, null, sprintId);
      }
      const id = ensureProjectId(scope, projectId);
      const dto = await commands.projectSprintReport(id, sprintId);
      return mapSprintReport(dto);
    },
  };
}
