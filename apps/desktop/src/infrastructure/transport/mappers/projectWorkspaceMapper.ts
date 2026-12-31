import type { ProjectWorkspace } from "@/domain/workspace/projectWorkspace";
import type { WorkspaceDto } from "@/infrastructure/generated/bindings";

/** Maps a workspace DTO to the domain. */
export function mapProjectWorkspace(dto: WorkspaceDto): ProjectWorkspace {
  return {
    id: dto.id,
    name: dto.name,
    projectIds: dto.project_ids,
  };
}
