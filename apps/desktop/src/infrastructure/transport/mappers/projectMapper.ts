import type { Project } from "@/domain/project/project";
import type { ProjectDto } from "@/infrastructure/generated/bindings";

export function mapProject(dto: ProjectDto): Project {
  return {
    id: dto.id,
    displayName: dto.display_name,
    path: dto.path,
  };
}
