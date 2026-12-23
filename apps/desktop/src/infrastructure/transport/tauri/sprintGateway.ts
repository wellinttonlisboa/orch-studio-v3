import type { SprintGateway } from "@/application/ports/sprintGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { SprintScope } from "@/domain/sprints/sprintScope";
import { commands } from "@/infrastructure/generated/bindings";
import { mapSprint, mapSprintReport } from "@/infrastructure/transport/mappers/sprintMapper";

function ensureProjectId(scope: SprintScope, projectId: string | null): string {
  if (scope !== "project" || !projectId) {
    throw new Error("Project id required for project-scoped sprint IPC");
  }
  return projectId;
}

export function createTauriSprintGateway(kind: TransportKind): SprintGateway {
  return {
    kind,
    async listSprints(scope, projectId) {
      if (scope === "global") {
        const dtos = await commands.listGlobalSprints();
        return dtos.map(mapSprint);
      }
      const id = ensureProjectId(scope, projectId ?? null);
      const dtos = await commands.listProjectSprints(id);
      return dtos.map(mapSprint);
    },
    async createSprint(scope, projectId, input) {
      if (scope === "global") {
        const dto = await commands.createGlobalSprint(
          input.name,
          input.goal,
          input.startDateUnixMs,
          input.endDateUnixMs,
        );
        return mapSprint(dto);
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
        await commands.updateGlobalSprint(
          sprintId,
          input.name,
          input.goal,
          input.startDateUnixMs,
          input.endDateUnixMs,
          input.status ?? null,
        );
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
        await commands.deleteGlobalSprint(sprintId);
        return;
      }
      const id = ensureProjectId(scope, projectId);
      await commands.deleteProjectSprint(id, sprintId);
    },
    async getSprintReport(scope, projectId, sprintId) {
      if (scope === "global") {
        const dto = await commands.globalSprintReport(sprintId);
        return mapSprintReport(dto);
      }
      const id = ensureProjectId(scope, projectId);
      const dto = await commands.projectSprintReport(id, sprintId);
      return mapSprintReport(dto);
    },
  };
}
